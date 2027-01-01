<p align="center">
  <img src="docs/images/cover.png" alt="matdol memo: sticky notes that link into flows" width="820">
</p>

# matdol memo

Light, fast sticky notes for **Windows** and **Linux** that live in the system tray.
Notes are not just pinned to the desktop: they link into flows of parent and child notes, and you can look at
them as a map or on a timeline.

Written in Rust with [egui](https://github.com/emilk/egui). One small executable, no browser engine, no account, no network access.

## Download

The installers are in the [download](https://github.com/tjaykim/matdol-memo/tree/main/download) folder. Current version: 0.36.4.
Neither one needs administrator rights.

| System | File |
| --- | --- |
| Windows 10 / 11 (64-bit) | [matdol-memo-0.36.4-windows-setup.exe](https://github.com/tjaykim/matdol-memo/raw/main/download/matdol-memo-0.36.4-windows-setup.exe) |
| Linux (x86-64, glibc 2.31 or newer, GTK 3) | [matdol-memo-0.36.4-linux-install.sh](https://github.com/tjaykim/matdol-memo/raw/main/download/matdol-memo-0.36.4-linux-install.sh) |
| macOS | No installer. See [Building on macOS](#macos-experimental). |

### Windows

Run the setup file, choose a language (English is preselected) and follow the steps. It installs for the current user only, by default to
`%LOCALAPPDATA%\Programs\matdol memo`. The installer is not code-signed, so Windows SmartScreen may show a warning the
first time; choose *More info* and then *Run anyway* if you downloaded it from this repository.

To uninstall, use *Settings > Apps > matdol memo*. You are asked whether to delete your notes too (the default is to keep them).

### Linux

```sh
sh matdol-memo-0.36.4-linux-install.sh
```

Run it as your normal user, without `sudo`. It installs to `~/.local/lib/matdol-memo` and adds a menu entry.
To install without questions:

```sh
sh matdol-memo-0.36.4-linux-install.sh --lang en --autostart no
```

To uninstall: `sh ~/.local/lib/matdol-memo/uninstall.sh`

- GTK 3 and `libxkbcommon-x11` are needed. Most desktops already have them; the installer tells you if one is missing.
- The tray icon needs `libayatana-appindicator3` (or `libappindicator3`). Without it the app still works; use the
  right-click menu of a board instead. On GNOME the AppIndicator extension must also be enabled.
- MP4 recording needs `ffmpeg`. GIF recording does not.
- Korean, Japanese and Chinese text needs a font such as Noto Sans CJK.
- Global window positions and screen capture work on X11. On Wayland they are limited by the compositor.

## Features

**Notes that connect**
- Each *board* is a borderless window on your desktop. Boards hold notes, and notes can have child notes.
- Drag a title bar to reorder. Move or copy a note with all its children to another board.
- The manager window shows a **note map** (flows by group), a **timeline** (by date), groups and the trash.

**Quick writing**
- Click the text and type. The first line is the title.
- `- ` starts a bullet list, `` ` `` followed by a space starts a to-do, `1. ` a numbered list. `Tab` and `Shift+Tab` change the level.
- Bold, italic, text color and size, fonts, and optional Markdown styling as you type.
- Paste images, drop files, and quote attachments in the text with `@img1` or `@file1`.
- The cursor and a small bubble show the current keyboard language.

**Windows that stay out of the way**
- Pin a board on top, set its opacity, fold it, hide its title bar, or snap it to other boards.
- Fold a note into a small paper tag at the bottom of the board.

**Screen capture**
- Capture the whole screen, an area, a window or the last area again, with an optional delay.
- Record the screen as GIF or MP4.

**17 languages**
- English, 한국어, 日本語, 简体中文, 繁體中文, Español, Français, Deutsch, Italiano, Português, Русский, Türkçe,
  Tiếng Việt, ไทย, Bahasa Indonesia, हिन्दी, العربية
- The translations have not been reviewed by native speakers. Corrections are welcome.

<p align="center">
  <img src="docs/images/boards.png" alt="Two boards with notes, lists and tags" width="820">
</p>
<p align="center">
  <img src="docs/images/map.png" alt="The note map in the manager window" width="820">
</p>

## Shortcuts

| Keys | Action |
| --- | --- |
| `Ctrl+N`, or double-click an empty spot | New note |
| `Enter` | Edit the selected note |
| `Ctrl+S`, `Ctrl+Enter` | Save and close |
| `Ctrl+Shift+Enter` | Save, close and fold the board |
| `Ctrl+B`, `Ctrl+I` | Bold, italic |
| `F2` | Rename the board |
| Double-click the title bar | Fold or unfold the board |
| `Shift`+click on a pinned board | Send it behind other windows for a moment |
| `Esc` | Stop editing, close a menu, cancel |
| `F1` | Help |

## Your data

Notes are stored only on your computer, as a plain JSON file with attachments next to it:

- Windows: `%APPDATA%\matdol-memo`
- Linux: `~/.local/share/matdol-memo`

You can move this folder in *Manager > Settings*. A backup is made once a day and the last 14 are kept.
The notes are **not encrypted**, so do not store passwords in them.

## Building from source

Install [Rust](https://rustup.rs), then:

```sh
git clone https://github.com/tjaykim/matdol-memo.git
cd matdol-memo
cargo build --release
```

The program is `target/release/matdol-memo` (`matdol-memo.exe` on Windows). Run the tests with `cargo test`.

### Linux

```sh
sudo apt install build-essential pkg-config libgtk-3-dev   # Debian, Ubuntu
```

### Windows

The build works with the default MSVC toolchain, but the program icon is embedded only with the GNU toolchain
(`x86_64-pc-windows-gnu`), which is what the released file uses. To cross-compile from Linux:

```sh
sudo apt install mingw-w64
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

### macOS (experimental)

There is no ready-made macOS version, but you can build one yourself:

```sh
xcode-select --install      # Apple command line tools
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
git clone https://github.com/tjaykim/matdol-memo.git
cd matdol-memo
cargo build --release
./target/release/matdol-memo
```

To make a double-clickable app from the result:

```sh
APP="matdol memo.app/Contents"
mkdir -p "$APP/MacOS"
cp target/release/matdol-memo "$APP/MacOS/"
cat > "$APP/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>matdol-memo</string>
  <key>CFBundleIdentifier</key><string>io.github.tjaykim.matdol-memo</string>
  <key>CFBundleName</key><string>matdol memo</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
```

Known limits on macOS: it builds on GitHub's macOS machines, but it has not been tried out on a real Mac yet. Screen capture and recording, start at login and
single-instance checking are not implemented there. Data is stored in `~/Library/Application Support/matdol-memo`.

### Making the installers

After building the Linux and Windows programs on Linux, with [NSIS](https://nsis.sourceforge.io) installed:

```sh
sh installer/build-installers.sh dist
```

A program built this way needs a glibc at least as new as the build machine's. The released Linux file is built with
[cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) for the target `x86_64-unknown-linux-gnu.2.31` so that it also runs on older systems.

## License and notices

matdol memo is released under the [MIT License](LICENSE).

It uses open source libraries and fonts, each under its own license. Sources and license texts are listed in
[NOTICE.md](NOTICE.md) and [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).
No video codec is included: MP4 recording uses the H.264 encoder that comes with Windows, or `ffmpeg` if it is installed on Linux.

<sub>AI note. The code of this project was written with the help of AI.</sub>

<sub>Patent note. Indicating the current input language by the color of the text cursor was described in U.S. Patent No. 6,014,616
(filed in 1997), which has expired. This note is for information only. It is not legal advice, and it is not a guarantee that no
other patents apply.</sub>
