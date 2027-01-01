//! Help window text: Indonesian
use crate::help::{Section, Ui};

pub const SECTIONS: &[Section] = &[
    Section {
        title: "Dasar",
        items: &[
            "Setiap papan terbuka sebagai jendela tanpa bingkai di desktop, seperti kertas tempel.",
            "Seret bilah judul untuk memindahkan jendela. Arahkan ke tepi atau sudut mana pun: tepi itu berkedip, dan menyeretnya mengubah ukuran.",
            "Klik kanan bilah judul atau tempat kosong untuk menu papan; klik kanan memo untuk menu memo.",
            "Memo terhubung sebagai induk dan anak sehingga membentuk alur. Seret baris judul memo untuk mengubah urutan.",
            "Klik ikon baki untuk membawa papan ke depan. Menu baki berisi papan baru, pengelola, kumpulkan semua papan ke dalam layar, dan keluar.",
        ],
    },
    Section {
        title: "Menulis",
        items: &[
            "Klik teks untuk mengedit langsung di tempat. Baris pertama adalah judul.",
            "Awali baris dengan - * + = dan spasi untuk daftar (•); dengan ` ' ; dan spasi untuk kotak tugas (☐/☑).",
            "Enter = butir baru (Shift+Enter juga, secara bawaan; di Setelan bisa diubah menjadi ganti baris dalam butir), Tab / Shift+Tab = menjorok masuk / keluar. Esc = selesai mengedit.",
            "Delete di akhir butir, atau Backspace di awal butir berikutnya, menggabungkan keduanya (tanda butir hilang). Shift+Tab di awal butir tingkat atas menjadikannya teks biasa.",
            "Tempel gambar dengan Ctrl+V dan lepaskan berkas ke papan. Tulis @img1 atau @file1 di teks untuk mengutipnya.",
            "Klik gambar di teks untuk melihatnya lebih besar; klik kanan untuk menu lampiran (salin, buka, buka folder, hapus). Saat mengedit, seret gambar untuk memindahkannya.",
            "Klik kanan saat mengedit untuk tebal, miring, warna dan ukuran teks, serta potong/salin/tempel. Ctrl+B tebal, Ctrl+I miring.",
            "Menu memo › Fon (lebar tetap Korea atau Latin, Gothic, Myeongjo, Latin tanpa kait atau berkait). Fon bawaan ada di Setelan.",
            "Menu memo › Gaya Markdown: # judul, **tebal**, *miring*, `kode`, > kutipan dan [teks](url) langsung bergaya saat diketik.",
            "Kursor dan gelembung kecil menunjukkan bahasa papan ketik saat ini: Inggris = kursor hitam dan ‘a’, bahasa lain = kursor biru dan huruf bahasa itu (ㄱ, あ, 中, я, ع, de …). Saat Caps Lock menyala, kursor lebih tebal.",
        ],
    },
    Section {
        title: "Tampilan dan jendela",
        items: &[
            "Warna jendela dan latar memo: titik warna di menu klik kanan; titik pelangi untuk warna apa pun. Latar memo juga berlaku untuk sub-memonya.",
            "Menu memo › ⇄ Pindahkan atau salin ke papan lain: memindahkan atau menyalin memo (beserta sub-memo) ke bagian bawah papan lain. Salinan mendapat salinan lampirannya sendiri. Latar papan sedikit menggelap dari warna pilihan di kiri atas ke kanan bawah.",
            "Penggeser di bilah judul mengatur keburaman jendela. Papan baru memakai keburaman terakhir yang Anda atur.",
            "Pin di ujung kiri bilah judul menjaga papan itu selalu di atas. Klik kanan pin yang aktif, atau Shift+klik (tombol mana pun) di mana saja pada papan, untuk mengirimnya ke belakang jendela lain sebentar; papan kembali ke atas 2 detik setelah tetikus meninggalkan areanya.",
            "Tombol ^ di kiri ＋ menyembunyikan bilah judul (milik papan atau memo yang dibentangkan). Arahkan ke garis tipis yang tersisa untuk mengintip; klik ganda untuk menampilkannya lagi.",
            "Jendela menempel ke papan lain dan tepi layar bila dilepas di dekatnya (dapat dimatikan di Setelan).",
            "Lingkaran kecil di baris judul memo (atau Menu memo › Jadikan tombol) mengubah memo menjadi label kertas kecil di bawah papan. Menyeret label juga mengubah urutan memo di papan; klik ganda label untuk mengembalikannya; ▾ di kiri menyembunyikan barisnya.",
            "Papan yang dilipat menampilkan lingkaran berisi huruf pertama tiap memo; klik untuk menuju memo itu. Klik kanan ▶ untuk mengintip: papan terlipat lagi saat tetikus pergi, atau tetap terbuka bila Anda mengklik memo.",
        ],
    },
    Section {
        title: "Tangkapan layar",
        items: &[
            "Menu klik kanan › 📷 Tangkap layar…: pilih area (seluruh layar, persegi, jendela yang diklik, atau area terakhir) dan jeda mulai (langsung, 1, 3, 5, atau 10 detik), lalu mulai. Pilihan Anda disimpan untuk berikutnya. Papan disembunyikan selama penangkapan. Saat merekam area atau jendela, Anda memilih dulu lalu hitung mundur dimulai.",
            "Tangkapan dan GIF terkumpul dalam satu memo ‘Tangkapan’ per papan. Bila diambil saat mengedit, gambar juga masuk di posisi kursor memo itu (menghapus di satu tempat menghapus di keduanya). Tangkapan menampilkan gambar mini berdampingan: klik untuk menampilkannya di folder (jendela Explorer yang sudah terbuka dibawa ke depan), klik ganda untuk membuka berkas. Klik kanan › ‘Hapus semua’ juga menghapus berkas. Berkas ada di attachments/capture dalam folder data, dengan nama berawalan img1_, gif1_, atau vid1_. Memo Tangkapan tidak dapat dihapus dan tersembunyi bila kosong. Tangkapan juga disalin ke papan klip.",
            "🎞 Rekam layar…: pilih format (GIF atau MP4), area (seluruh layar, persegi, area terakhir), bingkai per detik, dan durasi, lalu mulai. ■ di kotak rekaman kecil menghentikan lebih awal. MP4 memakai pengode H.264 bawaan Windows; di Linux perlu ffmpeg terpasang.",
            "Saat memilih area, Esc atau klik kanan = batal.",
        ],
    },
    Section {
        title: "Merapikan dan menyimpan",
        items: &[
            "Pengelola: papan, peta memo (alur per grup), linimasa (per tanggal), grup, tempat sampah, dan setelan.",
            "Memo yang dihapus tetap di tempat sampah sampai Anda memakai ‘Hapus permanen’.",
            "Menu papan › Ekspor sebagai Markdown.",
            "Setelan: bahasa (17 bahasa), mulai saat masuk, memindahkan folder data.",
        ],
    },
];

pub const KEYS: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · klik ganda tempat kosong", "memo baru"),
    ("Enter", "edit memo terpilih"),
    ("Ctrl+S · Ctrl+Enter", "simpan dan tutup"),
    ("Ctrl+Shift+Enter", "simpan, tutup, dan lipat papan"),
    ("F2", "ganti nama papan"),
    ("klik ganda bilah judul", "lipat/bentangkan papan"),
    ("Shift+klik", "kirim papan tersemat ke belakang sebentar"),
    ("Ctrl+C / X / V / A / Z", "salin / potong / tempel / pilih semua / urungkan"),
    ("Ctrl+B / Ctrl+I", "tebal / miring"),
    ("Esc", "selesai mengedit, tutup menu atau jendela, batal ganti nama atau tangkapan"),
    ("F1", "bantuan ini"),
];

pub const UI: Ui = Ui {
    title: "matdol memo — Bantuan",
    keys: "Pintasan",
    data: "Data Anda",
    saved_at: "Disimpan di",
    backup: "Cadangan dibuat sekali sehari (14 terakhir disimpan). Berkas dari versi lama tetap dapat dibaca.",
    license: "Lisensi MIT",
    close: "Tutup",
};
