//! MP4 (H.264) recording. No codec is bundled; the one already in the operating system is used:
//! - Windows: the H.264 encoder and MP4 writer of Media Foundation (part of Windows 10/11; N editions need the Media Feature Pack)
//! - Linux: the installed ffmpeg (libx264 or libopenh264). Without it MP4 recording is unavailable

use crate::i18n::tr;
use image::RgbaImage;
use std::path::Path;

/// Whether MP4 recording is possible (on Linux ffmpeg is looked up once and remembered)
pub fn available() -> bool {
    #[cfg(windows)]
    {
        mf::available()
    }
    #[cfg(not(windows))]
    {
        ffmpeg_encoder().is_some()
    }
}

/// H.264 encoder offered by ffmpeg (the first found)
#[cfg(not(windows))]
fn ffmpeg_encoder() -> Option<&'static str> {
    static ENC: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();
    *ENC.get_or_init(|| {
        let out = std::process::Command::new("ffmpeg").args(["-hide_banner", "-encoders"]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output().ok()?;
        let s = String::from_utf8_lossy(&out.stdout);
        ["libx264", "libopenh264"].into_iter().find(|e| s.lines().any(|l| l.split_whitespace().nth(1) == Some(*e)))
    })
}

/// First frame of a video (for thumbnails). Windows = the thumbnail Explorer shows, Linux = ffmpeg
pub fn first_frame(path: &Path) -> Option<RgbaImage> {
    #[cfg(windows)]
    {
        shell_thumb::get(path)
    }
    #[cfg(not(windows))]
    {
        use std::process::{Command, Stdio};
        let out = Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-i"])
            .arg(path)
            .args(["-frames:v", "1", "-vf", "scale=w='min(480,iw)':h=-2", "-f", "image2pipe", "-c:v", "png", "-"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        image::load_from_memory(&out.stdout).ok().map(|im| im.to_rgba8())
    }
}

#[cfg(windows)]
mod shell_thumb {
    use image::RgbaImage;
    use windows::core::HSTRING;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_THUMBNAILONLY};

    pub fn get(path: &std::path::Path) -> Option<RgbaImage> {
        unsafe {
            let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let r = read(path);
            if com {
                CoUninitialize();
            }
            r
        }
    }

    unsafe fn read(path: &std::path::Path) -> Option<RgbaImage> {
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(path.as_os_str()), None).ok()?;
        let hbm = item.GetImage(SIZE { cx: 480, cy: 360 }, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK).ok()?;
        let mut bm = BITMAP::default();
        GetObjectW(hbm.into(), std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _));
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        let mut out = None;
        if w > 0 && h > 0 {
            let mut bi = BITMAPINFO::default();
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h; // Top to bottom
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let mut px = vec![0u8; w as usize * h as usize * 4];
            let dc = GetDC(None);
            let n = GetDIBits(dc, hbm, 0, h as u32, Some(px.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS);
            ReleaseDC(None, dc);
            if n > 0 {
                for c in px.chunks_exact_mut(4) {
                    c.swap(0, 2);
                    c[3] = 255;
                }
                out = RgbaImage::from_raw(w as u32, h as u32, px);
            }
        }
        let _ = DeleteObject(hbm.into());
        out
    }
}

/// Make the frame size even (H.264 4:2:0 only accepts even sizes)
pub fn even_size(w: u32, h: u32) -> (u32, u32) {
    ((w & !1).max(2), (h & !1).max(2))
}

/// Fit a frame to (w, h): unchanged if equal, cropped if slightly larger, otherwise scaled
fn fit(img: &RgbaImage, w: u32, h: u32) -> std::borrow::Cow<'_, RgbaImage> {
    if img.width() == w && img.height() == h {
        std::borrow::Cow::Borrowed(img)
    } else if img.width() >= w && img.height() >= h && img.width() - w <= 1 && img.height() - h <= 1 {
        std::borrow::Cow::Owned(image::imageops::crop_imm(img, 0, 0, w, h).to_image())
    } else {
        std::borrow::Cow::Owned(image::imageops::resize(img, w, h, image::imageops::FilterType::Triangle))
    }
}

pub struct Writer {
    w: u32,
    h: u32,
    frames: u64,
    #[cfg(windows)]
    mf: mf::Mf,
    #[cfg(not(windows))]
    child: std::process::Child,
}

impl Writer {
    /// Start writing an MP4 at path. (w, h) must be even
    pub fn new(path: &Path, w: u32, h: u32, fps: u32) -> Result<Writer, String> {
        let (w, h) = even_size(w, h);
        let fps = fps.clamp(1, 60);
        #[cfg(windows)]
        {
            let mf = mf::Mf::new(path, w, h, fps).map_err(|e| format!("{e} — {}", tr("Windows 의 H.264 인코더를 열 수 없습니다. N 에디션이면 Media Feature Pack 을 설치하세요.")))?;
            Ok(Writer { w, h, frames: 0, mf })
        }
        #[cfg(not(windows))]
        {
            use std::process::{Command, Stdio};
            let enc = ffmpeg_encoder().ok_or_else(|| tr("Linux 에서는 ffmpeg 가 설치되어 있어야 MP4 로 녹화할 수 있습니다.").to_string())?;
            let mut cmd = Command::new("ffmpeg");
            cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba"])
                .arg("-s")
                .arg(format!("{w}x{h}"))
                .arg("-r")
                .arg(fps.to_string())
                .args(["-i", "-", "-c:v", enc]);
            if enc == "libx264" {
                cmd.args(["-preset", "veryfast", "-crf", "23", "-tune", "stillimage"]);
            } else {
                cmd.arg("-b:v").arg(bitrate(w, h, fps).to_string());
            }
            cmd.args(["-pix_fmt", "yuv420p", "-movflags", "+faststart"]).arg(path).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
            let child = cmd.spawn().map_err(|e| format!("ffmpeg: {e}"))?;
            Ok(Writer { w, h, frames: 0, child })
        }
    }

    /// Write a frame n times (fills time lost to delays with the same picture)
    pub fn frame(&mut self, img: &RgbaImage, n: u32) -> Result<(), String> {
        let img = fit(img, self.w, self.h);
        for _ in 0..n.max(1) {
            #[cfg(windows)]
            self.mf.write(&img, self.frames).map_err(|e| e.to_string())?;
            #[cfg(not(windows))]
            {
                use std::io::Write;
                let stdin = self.child.stdin.as_mut().ok_or("ffmpeg stdin")?;
                if let Err(e) = stdin.write_all(img.as_raw()) {
                    return Err(format!("ffmpeg: {e} {}", self.stderr_text()));
                }
            }
            self.frames += 1;
        }
        Ok(())
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// Finish (closes the file)
    pub fn finish(self) -> Result<(), String> {
        #[cfg(windows)]
        {
            self.mf.finish().map_err(|e| e.to_string())
        }
        #[cfg(not(windows))]
        {
            let mut me = self;
            drop(me.child.stdin.take());
            let st = me.child.wait().map_err(|e| e.to_string())?;
            if st.success() {
                Ok(())
            } else {
                Err(format!("ffmpeg: {} {}", st, me.stderr_text()))
            }
        }
    }

    #[cfg(not(windows))]
    fn stderr_text(&mut self) -> String {
        use std::io::Read;
        let mut s = String::new();
        if let Some(mut e) = self.child.stderr.take() {
            let _ = e.read_to_string(&mut s);
        }
        s.lines().last().unwrap_or("").to_string()
    }
}

/// Suitable bitrate for screen recording (bit/s): proportional to pixels x frames per second, 1-12 Mbps
fn bitrate(w: u32, h: u32, fps: u32) -> u32 {
    ((w as f64 * h as f64 * fps as f64 * 0.12) as u32).clamp(1_000_000, 12_000_000)
}

#[cfg(windows)]
mod mf {
    //! Media Foundation is loaded at run time (so the app still starts on N editions without mfplat.dll; only MP4 recording is unavailable)
    use super::bitrate;
    use image::RgbaImage;
    use std::ffi::c_void;
    use windows::core::{Interface, Result, HRESULT, HSTRING, PCSTR, PCWSTR};
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    type FnStartup = unsafe extern "system" fn(u32, u32) -> HRESULT;
    type FnShutdown = unsafe extern "system" fn() -> HRESULT;
    type FnAttrs = unsafe extern "system" fn(*mut *mut c_void, u32) -> HRESULT;
    type FnWriter = unsafe extern "system" fn(PCWSTR, *mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT;
    type FnNew = unsafe extern "system" fn(*mut *mut c_void) -> HRESULT;
    type FnBuffer = unsafe extern "system" fn(u32, *mut *mut c_void) -> HRESULT;

    #[derive(Clone, Copy)]
    struct Api {
        startup: FnStartup,
        shutdown: FnShutdown,
        attrs: FnAttrs,
        writer: FnWriter,
        media_type: FnNew,
        sample: FnNew,
        buffer: FnBuffer,
    }

    fn not_found() -> windows::core::Error {
        windows::core::Error::new(HRESULT(0x8007007Eu32 as i32), "mfplat.dll / mfreadwrite.dll")
    }

    /// Look up the needed functions in mfplat.dll and mfreadwrite.dll (once)
    fn api() -> Result<Api> {
        static API: std::sync::OnceLock<Option<Api>> = std::sync::OnceLock::new();
        API.get_or_init(|| unsafe {
            let plat = LoadLibraryW(&HSTRING::from("mfplat.dll")).ok()?;
            let rw = LoadLibraryW(&HSTRING::from("mfreadwrite.dll")).ok()?;
            let f = |m, n: &[u8]| GetProcAddress(m, PCSTR(n.as_ptr()));
            Some(Api {
                startup: std::mem::transmute(f(plat, b"MFStartup\0")?),
                shutdown: std::mem::transmute(f(plat, b"MFShutdown\0")?),
                attrs: std::mem::transmute(f(plat, b"MFCreateAttributes\0")?),
                writer: std::mem::transmute(f(rw, b"MFCreateSinkWriterFromURL\0")?),
                media_type: std::mem::transmute(f(plat, b"MFCreateMediaType\0")?),
                sample: std::mem::transmute(f(plat, b"MFCreateSample\0")?),
                buffer: std::mem::transmute(f(plat, b"MFCreateMemoryBuffer\0")?),
            })
        })
        .ok_or_else(not_found)
    }

    /// Whether mfplat.dll etc. are present so MP4 recording works
    pub fn available() -> bool {
        api().is_ok()
    }

    unsafe fn new_obj<T: Interface>(f: FnNew) -> Result<T> {
        let mut p = std::ptr::null_mut();
        f(&mut p).ok()?;
        Ok(T::from_raw(p))
    }

    pub struct Mf {
        api: Api,
        writer: Option<IMFSinkWriter>,
        stream: u32,
        w: u32,
        h: u32,
        dur: i64,
        com: bool,
    }

    impl Mf {
        pub fn new(path: &std::path::Path, w: u32, h: u32, fps: u32) -> Result<Mf> {
            let api = api()?;
            unsafe {
                // Start COM and Media Foundation on this worker thread
                let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
                if let Err(e) = (api.startup)(MF_VERSION, MFSTARTUP_FULL).ok() {
                    if com {
                        CoUninitialize();
                    }
                    return Err(e);
                }
                let r = (|| -> Result<IMFSinkWriter> {
                    let mut pa = std::ptr::null_mut();
                    (api.attrs)(&mut pa, 2).ok()?;
                    let attrs = IMFAttributes::from_raw(pa);
                    attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
                    attrs.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
                    let url = HSTRING::from(path.as_os_str());
                    let mut pw = std::ptr::null_mut();
                    (api.writer)(PCWSTR(url.as_ptr()), std::ptr::null_mut(), attrs.as_raw(), &mut pw).ok()?;
                    Ok(IMFSinkWriter::from_raw(pw))
                })();
                let r = r.and_then(|writer| {
                    let size = ((w as u64) << 32) | h as u64;
                    let rate = ((fps as u64) << 32) | 1;
                    let par = (1u64 << 32) | 1;

                    let out: IMFMediaType = new_obj(api.media_type)?;
                    out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                    out.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
                    out.SetUINT32(&MF_MT_AVG_BITRATE, bitrate(w, h, fps))?;
                    out.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                    out.SetUINT64(&MF_MT_FRAME_SIZE, size)?;
                    out.SetUINT64(&MF_MT_FRAME_RATE, rate)?;
                    out.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, par)?;
                    let stream = writer.AddStream(&out)?;

                    let inp: IMFMediaType = new_obj(api.media_type)?;
                    inp.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                    inp.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
                    inp.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                    inp.SetUINT64(&MF_MT_FRAME_SIZE, size)?;
                    inp.SetUINT64(&MF_MT_FRAME_RATE, rate)?;
                    inp.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, par)?;
                    // Positive = top to bottom (RGB32 is bottom to top by default and would appear flipped)
                    inp.SetUINT32(&MF_MT_DEFAULT_STRIDE, w * 4)?;
                    writer.SetInputMediaType(stream, &inp, None::<&IMFAttributes>)?;
                    writer.BeginWriting()?;
                    Ok(Mf { api, writer: Some(writer), stream, w, h, dur: 10_000_000 / fps as i64, com })
                });
                if r.is_err() {
                    let _ = (api.shutdown)();
                    if com {
                        CoUninitialize();
                    }
                }
                r
            }
        }

        /// Convert one RGBA frame to BGRA and write it. i = frame number (time = i x frame duration)
        pub fn write(&mut self, img: &RgbaImage, i: u64) -> Result<()> {
            unsafe {
                let len = self.w * self.h * 4;
                let mut pb = std::ptr::null_mut();
                (self.api.buffer)(len, &mut pb).ok()?;
                let buf = IMFMediaBuffer::from_raw(pb);
                let mut p: *mut u8 = std::ptr::null_mut();
                buf.Lock(&mut p, None, None)?;
                let dst = std::slice::from_raw_parts_mut(p, len as usize);
                for (d, s) in dst.chunks_exact_mut(4).zip(img.as_raw().chunks_exact(4)) {
                    d[0] = s[2];
                    d[1] = s[1];
                    d[2] = s[0];
                    d[3] = 255;
                }
                buf.Unlock()?;
                buf.SetCurrentLength(len)?;
                let sample: IMFSample = new_obj(self.api.sample)?;
                sample.AddBuffer(&buf)?;
                sample.SetSampleTime(i as i64 * self.dur)?;
                sample.SetSampleDuration(self.dur)?;
                self.writer.as_ref().ok_or_else(not_found)?.WriteSample(self.stream, &sample)
            }
        }

        pub fn finish(self) -> Result<()> {
            match &self.writer {
                Some(w) => unsafe { w.Finalize() },
                None => Ok(()),
            }
        }
    }

    impl Drop for Mf {
        fn drop(&mut self) {
            // Release the writer before shutting down Media Foundation
            self.writer = None;
            unsafe {
                let _ = (self.api.shutdown)();
                if self.com {
                    CoUninitialize();
                }
            }
        }
    }
}

#[cfg(all(test, not(windows)))]
mod tests {
    #[test]
    fn mp4_writes_with_gap_fill() {
        if !super::available() {
            return;
        }
        let out = std::env::temp_dir().join("matdol-videorec-test.mp4");
        // Odd size → rounded to even
        let mut w = super::Writer::new(&out, 321, 241, 10).unwrap();
        for i in 0..10u32 {
            let img = image::RgbaImage::from_fn(321, 241, |x, y| image::Rgba([(x + i * 20) as u8, y as u8, 128, 255]));
            w.frame(&img, if i == 5 { 3 } else { 1 }).unwrap();
        }
        assert_eq!(w.frames(), 12);
        w.finish().unwrap();
        assert!(std::fs::metadata(&out).unwrap().len() > 1000);
    }
}
