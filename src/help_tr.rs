//! Help window text: Turkish
use crate::help::{Section, Ui};

pub const SECTIONS: &[Section] = &[
    Section {
        title: "Temel bilgiler",
        items: &[
            "Her pano masaüstünde yapışkan not gibi kendi çerçevesiz penceresinde açılır.",
            "Pencereyi taşımak için başlık çubuğunu sürükleyin. Bir kenara ya da köşeye gelin: yanıp söner, sürükleyince boyut değişir.",
            "Pano menüsü için başlık çubuğuna veya boş yere, not menüsü için nota sağ tıklayın.",
            "Notlar üst ve alt not olarak bağlanıp bir akış oluşturur. Sırayı değiştirmek için notun başlık satırını sürükleyin.",
            "Tepsi simgesine tıklayınca panolar öne gelir. Tepsi menüsünde yeni pano, yönetici, tüm panoları ekrana topla ve çıkış vardır.",
        ],
    },
    Section {
        title: "Yazma",
        items: &[
            "Metne tıklayınca olduğu yerde düzenlenir. İlk satır başlıktır.",
            "Satıra - * + = ve boşlukla başlarsanız liste (•), ` ' ; ve boşlukla başlarsanız yapılacak kutusu (☐/☑) olur.",
            "Enter = yeni madde (varsayılan olarak Shift+Enter de; Ayarlar’da madde içi satır sonu yapılabilir), Tab / Shift+Tab = içeri / dışarı girinti. Esc = düzenlemeyi bitir.",
            "Maddenin sonunda Delete ya da sonraki maddenin başında Backspace iki maddeyi birleştirir (madde imi kalkar). En üst düzey maddenin başında Shift+Tab onu düz metne çevirir.",
            "Resimleri Ctrl+V ile yapıştırın, dosyaları panoya bırakın. Anmak için metne @img1 veya @file1 yazın.",
            "Metindeki resme tıklayınca büyük görünür; ek menüsü (kopyala, aç, klasörü aç, sil) için sağ tıklayın. Düzenlerken resmi sürükleyerek taşıyabilirsiniz.",
            "Düzenlerken sağ tık: kalın, italik, metin rengi ve boyutu, kes/kopyala/yapıştır. Ctrl+B kalın, Ctrl+I italik.",
            "Not menüsü › Yazı tipi (eş aralıklı Korece veya Latin, Gotik, Myeongjo, Latin tırnaklı veya tırnaksız). Varsayılan yazı tipi Ayarlar’dadır.",
            "Not menüsü › Markdown biçimi: # başlık, **kalın**, *italik*, `kod`, > alıntı ve [metin](url) yazarken biçimlenir.",
            "İmleç ve küçük bir balon geçerli klavye dilini gösterir: İngilizce = siyah imleç ve ‘a’, diğer diller = mavi imleç ve dilin işareti (ㄱ, あ, 中, я, ع, de …). Caps Lock açıkken imleç daha kalındır.",
        ],
    },
    Section {
        title: "Görünüm ve pencereler",
        items: &[
            "Pencere rengi ve not arka planı: sağ tık menüsündeki renk noktaları; gökkuşağı noktası istediğiniz rengi seçtirir. Notun arka planı alt notlarına da uygulanır.",
            "Not menüsü › ⇄ Başka panoya taşı veya kopyala: notu (alt notlarıyla) başka bir panonun sonuna taşır veya kopyalar. Kopya, eklerin kendi kopyalarını alır. Pano arka planı sol üstteki seçili renkten sağ alta doğru biraz koyulaşır.",
            "Başlık çubuğundaki kaydırıcı pencere opaklığını ayarlar. Yeni panolar son ayarladığınız opaklığı alır.",
            "Başlık çubuğunun en solundaki raptiye panoyu hep üstte tutar. Etkin raptiyeye sağ tıklamak ya da panonun herhangi bir yerine Shift+tıklamak (iki düğme de olur) onu kısa süre diğer pencerelerin arkasına gönderir; fare alanından çıktıktan 2 saniye sonra geri gelir.",
            "＋ solundaki ^ düğmesi başlık çubuğunu gizler (panonun ya da genişletilmiş notun). Kalan ince şeride gelince kısa süre görünür; çift tıklayınca yeniden hep görünür.",
            "Pencereler, yakına bırakılınca diğer panolara ve ekran kenarlarına yapışır (Ayarlar’dan kapatılabilir).",
            "Notun başlık satırındaki küçük daire (ya da Not menüsü › Düğmeye küçült) notu panonun altında küçük bir kâğıt etikete çevirir. Etiketleri sürüklemek notların sırasını da değiştirir; çift tıklayınca not yerine döner; soldaki ▾ sırayı gizler.",
            "Daraltılmış pano her notun ilk harfini bir dairede gösterir; o nota gitmek için tıklayın. Göz atmak için ▶ üzerine sağ tıklayın: fare ayrılınca pano yine kapanır, bir nota tıklarsanız açık kalır.",
        ],
    },
    Section {
        title: "Ekran yakalama",
        items: &[
            "Sağ tık menüsü › 📷 Ekranı yakala…: alanı (tüm ekran, dikdörtgen, tıklanan pencere veya son alan) ve gecikmeyi (hemen, 1, 3, 5 veya 10 sn) seçip başlatın. Seçimleriniz bir sonraki sefer için saklanır. Yakalama sırasında panolar gizlenir. Alan veya pencere kaydederken önce seçim yapılır, sonra geri sayım başlar.",
            "Yakalamalar ve GIF’ler her panoda tek bir ‘Yakalamalar’ notunda toplanır. Düzenlerken alınan resim o notun imleç konumuna da girer (bir yerden silmek ikisinden de kaldırır). Yakalamalar küçük resimleri yan yana gösterir: klasörde göstermek için tıklayın (açık Gezgin penceresi öne gelir), dosyayı açmak için çift tıklayın. Sağ tık › ‘Tümünü sil’ dosyaları da siler. Dosyalar veri klasöründeki attachments/capture içindedir; adları img1_, gif1_ veya vid1_ ile başlar. Yakalamalar notu silinemez ve boşken gizlidir. Yakalamalar geçici belleğe de kopyalanır.",
            "🎞 Ekranı kaydet…: biçimi (GIF veya MP4), alanı (tüm ekran, dikdörtgen, son alan), saniyedeki kare sayısını ve süreyi seçip başlatın. Küçük kayıt kutusundaki ■ erken durdurur. MP4, Windows’un kendi H.264 kodlayıcısını kullanır; Linux’ta ffmpeg kurulu olmalıdır.",
            "Alan seçerken Esc veya sağ tık = iptal.",
        ],
    },
    Section {
        title: "Düzenleme ve saklama",
        items: &[
            "Yönetici: panolar, not haritası (gruplara göre akış), zaman çizelgesi (tarihe göre), gruplar, çöp kutusu ve ayarlar.",
            "Silinen notlar siz ‘Kalıcı olarak sil’ diyene kadar çöp kutusunda kalır.",
            "Pano menüsü › Markdown olarak dışa aktar.",
            "Ayarlar: dil (17 dil), oturum açınca başlatma, veri klasörünü taşıma.",
        ],
    },
];

pub const KEYS: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · boş yere çift tıkla", "yeni not"),
    ("Enter", "seçili notu düzenle"),
    ("Ctrl+S · Ctrl+Enter", "kaydet ve kapat"),
    ("Ctrl+Shift+Enter", "kaydet, kapat ve panoyu daralt"),
    ("F2", "panoyu yeniden adlandır"),
    ("başlık çubuğuna çift tıkla", "panoyu daralt/genişlet"),
    ("Shift+tıkla", "sabitlenmiş panoyu kısa süre arkaya gönder"),
    ("Ctrl+C / X / V / A / Z", "kopyala / kes / yapıştır / tümünü seç / geri al"),
    ("Ctrl+B / Ctrl+I", "kalın / italik"),
    ("Esc", "düzenlemeyi bitir, menü veya pencereyi kapat, adlandırmayı veya yakalamayı iptal et"),
    ("F1", "bu yardım"),
];

pub const UI: Ui = Ui {
    title: "matdol memo — Yardım",
    keys: "Kısayollar",
    data: "Verileriniz",
    saved_at: "Kayıt yeri",
    backup: "Günde bir kez yedek alınır (son 14 yedek saklanır). Eski sürümlerin dosyaları okunmaya devam eder.",
    license: "MIT Lisansı",
    close: "Kapat",
};
