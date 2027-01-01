//! Help window text: Vietnamese
use crate::help::{Section, Ui};

pub const SECTIONS: &[Section] = &[
    Section {
        title: "Cơ bản",
        items: &[
            "Mỗi bảng mở thành một cửa sổ không viền trên màn hình, giống như giấy ghi chú dán.",
            "Kéo thanh tiêu đề để di chuyển cửa sổ. Rê chuột tới cạnh hoặc góc bất kỳ: cạnh đó nhấp nháy, kéo để đổi kích thước.",
            "Nhấp chuột phải vào thanh tiêu đề hoặc chỗ trống để mở menu của bảng; vào ghi chú để mở menu của ghi chú.",
            "Các ghi chú nối với nhau theo quan hệ cha–con thành một dòng công việc. Kéo hàng tiêu đề của ghi chú để đổi thứ tự.",
            "Nhấp biểu tượng khay hệ thống để đưa các bảng lên trước. Menu khay có: bảng mới, trình quản lý, gom mọi bảng vào trong màn hình và thoát.",
        ],
    },
    Section {
        title: "Viết",
        items: &[
            "Nhấp vào nội dung để sửa ngay tại chỗ. Dòng đầu tiên là tiêu đề.",
            "Đầu dòng gõ - * + = và dấu cách để tạo danh sách (•); gõ ` ' ; và dấu cách để tạo ô việc cần làm (☐/☑).",
            "Enter = mục mới (mặc định Shift+Enter cũng vậy; trong Cài đặt có thể đổi thành xuống dòng trong cùng mục), Tab / Shift+Tab = lùi vào / lùi ra. Esc = ngừng sửa.",
            "Delete ở cuối mục, hoặc Backspace ở đầu mục kế tiếp, sẽ gộp hai mục (bỏ dấu đầu dòng). Shift+Tab ở đầu mục cấp cao nhất biến nó thành văn bản thường.",
            "Dán ảnh bằng Ctrl+V, thả tệp vào bảng. Viết @img1 hoặc @file1 trong nội dung để trích dẫn.",
            "Nhấp vào ảnh trong nội dung để xem lớn; nhấp chuột phải để mở menu đính kèm (sao chép, mở, mở thư mục, xóa). Khi đang sửa, kéo ảnh để đổi chỗ.",
            "Nhấp chuột phải khi đang sửa: đậm, nghiêng, màu và cỡ chữ, cắt/sao chép/dán. Ctrl+B đậm, Ctrl+I nghiêng.",
            "Menu ghi chú › Phông chữ (đơn cách tiếng Hàn hoặc Latinh, Gothic, Myeongjo, Latinh không chân hoặc có chân). Phông mặc định nằm trong Cài đặt.",
            "Menu ghi chú › Định dạng Markdown: # tiêu đề, **đậm**, *nghiêng*, `mã`, > trích dẫn và [chữ](url) được định dạng ngay khi gõ.",
            "Con trỏ và bong bóng nhỏ cho biết ngôn ngữ bàn phím đang dùng: tiếng Anh = con trỏ đen và ‘a’, ngôn ngữ khác = con trỏ xanh và chữ của ngôn ngữ đó (ㄱ, あ, 中, я, ع, de …). Khi bật Caps Lock, con trỏ dày hơn.",
        ],
    },
    Section {
        title: "Giao diện và cửa sổ",
        items: &[
            "Màu cửa sổ và màu nền ghi chú: các chấm màu trong menu chuột phải; chấm cầu vồng để chọn màu bất kỳ. Màu nền của ghi chú cũng áp dụng cho ghi chú con.",
            "Menu ghi chú › ⇄ Chuyển hoặc sao chép sang bảng khác: chuyển hoặc sao chép ghi chú (cùng ghi chú con) xuống cuối bảng khác. Bản sao có bản riêng của các tệp đính kèm. Nền bảng tối dần từ màu đã chọn ở góc trên bên trái xuống góc dưới bên phải.",
            "Thanh trượt trên thanh tiêu đề chỉnh độ mờ cửa sổ. Bảng mới dùng độ mờ bạn đặt lần cuối.",
            "Ghim ở đầu bên trái thanh tiêu đề giữ bảng đó luôn ở trên. Nhấp chuột phải vào ghim đang bật, hoặc Shift+nhấp (nút nào cũng được) vào bất kỳ đâu trên bảng, để tạm đưa nó ra sau; bảng trở lại trên cùng 2 giây sau khi chuột rời khỏi vùng đó.",
            "Nút ^ bên trái ＋ ẩn thanh tiêu đề (của bảng hoặc của ghi chú đang mở rộng). Rê chuột lên dải mỏng còn lại để xem; nhấp đúp vào nó để hiện lại thanh tiêu đề.",
            "Cửa sổ tự hút dính vào bảng khác và mép màn hình khi thả ở gần (có thể tắt trong Cài đặt).",
            "Vòng tròn nhỏ trên hàng tiêu đề của ghi chú (hoặc Menu ghi chú › Thu thành nút) biến ghi chú thành nhãn giấy nhỏ ở cuối bảng. Kéo nhãn cũng đổi thứ tự ghi chú trên bảng; nhấp đúp vào nhãn để trả về chỗ cũ; ▾ bên trái ẩn hàng nhãn.",
            "Bảng thu gọn hiện vòng tròn chứa chữ cái đầu của từng ghi chú; nhấp để tới ghi chú đó. Nhấp chuột phải vào ▶ để xem lướt: bảng gập lại khi chuột rời đi, hoặc giữ mở nếu bạn nhấp vào một ghi chú.",
        ],
    },
    Section {
        title: "Chụp màn hình",
        items: &[
            "Menu chuột phải › 📷 Chụp màn hình…: chọn vùng (toàn màn hình, hình chữ nhật, cửa sổ được nhấp hoặc vùng lần trước) và độ trễ (ngay, 1, 3, 5 hoặc 10 giây) rồi bắt đầu. Lựa chọn được giữ cho lần sau. Các bảng tạm ẩn trong lúc chụp. Khi ghi một vùng hoặc cửa sổ, bạn chọn trước rồi mới đếm ngược.",
            "Ảnh chụp và GIF được gom vào một ghi chú ‘Ảnh chụp’ duy nhất của mỗi bảng. Nếu chụp khi đang sửa, ảnh cũng được chèn tại con trỏ của ghi chú đó (xóa ở một nơi thì mất ở cả hai). Ảnh chụp hiện hình thu nhỏ cạnh nhau: nhấp để hiện tệp trong thư mục (nếu cửa sổ Explorer đó đang mở thì đưa lên trước), nhấp đúp để mở tệp. Nhấp chuột phải › ‘Xóa tất cả’ xóa cả tệp. Tệp nằm trong attachments/capture của thư mục dữ liệu, tên bắt đầu bằng img1_, gif1_ hoặc vid1_. Không thể xóa ghi chú Ảnh chụp và nó bị ẩn khi trống. Ảnh chụp cũng được chép vào bảng nhớ tạm.",
            "🎞 Ghi màn hình…: chọn định dạng (GIF hoặc MP4), vùng (toàn màn hình, hình chữ nhật, vùng lần trước), số khung hình mỗi giây và thời lượng rồi bắt đầu. ■ trong ô ghi nhỏ để dừng sớm. MP4 dùng bộ mã hóa H.264 có sẵn của Windows; trên Linux cần cài ffmpeg.",
            "Khi đang chọn vùng, Esc hoặc nhấp chuột phải = hủy.",
        ],
    },
    Section {
        title: "Sắp xếp và lưu giữ",
        items: &[
            "Trình quản lý: các bảng, bản đồ ghi chú (dòng theo nhóm), dòng thời gian (theo ngày), nhóm, thùng rác và cài đặt.",
            "Ghi chú đã xóa nằm trong thùng rác cho tới khi bạn chọn ‘Xóa vĩnh viễn’.",
            "Menu bảng › Xuất ra Markdown.",
            "Cài đặt: ngôn ngữ (17 ngôn ngữ), chạy khi đăng nhập, chuyển thư mục dữ liệu.",
        ],
    },
];

pub const KEYS: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · nhấp đúp chỗ trống", "ghi chú mới"),
    ("Enter", "sửa ghi chú đang chọn"),
    ("Ctrl+S · Ctrl+Enter", "lưu và đóng"),
    ("Ctrl+Shift+Enter", "lưu, đóng và thu gọn bảng"),
    ("F2", "đổi tên bảng"),
    ("nhấp đúp thanh tiêu đề", "thu gọn/mở rộng bảng"),
    ("Shift+nhấp", "tạm đưa bảng đã ghim ra sau"),
    ("Ctrl+C / X / V / A / Z", "sao chép / cắt / dán / chọn tất cả / hoàn tác"),
    ("Ctrl+B / Ctrl+I", "đậm / nghiêng"),
    ("Esc", "ngừng sửa, đóng menu hoặc cửa sổ, hủy đổi tên hoặc chụp"),
    ("F1", "trợ giúp này"),
];

pub const UI: Ui = Ui {
    title: "matdol memo — Trợ giúp",
    keys: "Phím tắt",
    data: "Dữ liệu của bạn",
    saved_at: "Lưu tại",
    backup: "Mỗi ngày tự động sao lưu một lần (giữ 14 bản gần nhất). Tệp lưu từ phiên bản cũ vẫn đọc được.",
    license: "Giấy phép MIT",
    close: "Đóng",
};
