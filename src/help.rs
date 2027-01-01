//! Help/About window: turning millstone, name and version, GitHub address, usage (17 languages: five here, the rest in help_*.rs)
use eframe::egui::{self, Color32, FontFamily, FontId, RichText, Vec2};
use std::time::Instant;

pub const GITHUB_URL: &str = "https://github.com/tjaykim/matdol-memo";
const FRAMES: usize = 72;
const COLS: usize = 12;
/// Time per revolution (seconds)
const TURN: f32 = 4.0;
static MILL_PNG: &[u8] = include_bytes!("../assets/mill_sheet.png");

pub struct Help {
    pub open: bool,
    pub focus: bool,
    tex: Option<egui::TextureHandle>,
    tex_px: u32,
    init_size: Option<[f32; 2]>,
    ppp: f32,
    t0: Instant,
    milk: Milk,
    last: Instant,
    phase: f32,
    fast: bool,
    /// Scroll the body to the top on the next draw
    to_top: bool,
    /// Fonts for the foreign characters in this language's text were checked
    glyphs: Option<crate::i18n::Lang>,
}

impl Default for Help {
    fn default() -> Self {
        Help { open: false, focus: false, tex: None, tex_px: 0, init_size: None, ppp: 0.0, t0: Instant::now(), milk: Milk::new(), last: Instant::now(), phase: 0.0, fast: false, to_top: true, glyphs: None }
    }
}

pub struct Section {
    pub title: &'static str,
    pub items: &'static [&'static str],
}

const KO: &[Section] = &[
    Section {
        title: "기본",
        items: &[
            "메모판마다 화면에 테두리 없는 메모 창이 하나씩 뜹니다 (스티커 메모처럼).",
            "제목줄을 끌면 창이 움직입니다. 네 테두리나 네 모서리에 마우스를 대면 그 테두리가 깜박이고, 끌면 크기가 바뀝니다.",
            "제목줄이나 빈 곳을 우클릭하면 메모판 메뉴, 메모를 우클릭하면 메모 메뉴가 나옵니다.",
            "메모는 상위·하위로 이어져 하나의 흐름이 됩니다. 메모 제목줄을 끌어 순서를 바꿉니다.",
            "트레이 아이콘을 누르면 메모 창들이 맨 앞으로 나옵니다. 트레이 메뉴에서 새 메모판, 관리 창, 메모판 모두 화면 안으로 모으기, 종료.",
        ],
    },
    Section {
        title: "쓰기",
        items: &[
            "본문을 누르면 그 자리에서 바로 편집합니다. 맨 윗줄이 제목입니다.",
            "줄 첫머리에 - * + = 와 빈칸 → 목록 (•). ` ' ; 와 빈칸 → 할 일 체크박스 (☐/☑).",
            "Enter = 새 항목 (Shift+Enter 도 기본은 새 항목, 설정에서 '같은 항목 안 줄바꿈'으로 바꿀 수 있음), Tab / Shift+Tab = 단계 내리기/올리기. Esc = 입력 끝내기.",
            "항목 끝에서 Delete, 또는 다음 항목 첫 글자에서 Backspace = 두 항목을 합침 (글머리 기호는 빠짐). 맨 윗단계 첫 글자에서 Shift+Tab = 보통 문장으로.",
            "그림은 Ctrl+V 로 붙여 넣고, 파일은 끌어다 놓습니다. 본문에 @img1, @file1 처럼 쓰면 인용이 됩니다.",
            "본문 속 그림을 누르면 크게 보이고, 우클릭하면 첨부 메뉴(복사하기, 열기, 폴더 열기, 지우기)가 나옵니다. 편집 중에는 그림을 끌어 자리를 옮깁니다.",
            "편집 중 우클릭 = 굵게·기울임·글자색·크기, 잘라내기·복사·붙여넣기. Ctrl+B 굵게, Ctrl+I 기울임.",
            "메모 메뉴 › 글꼴 (고정폭 한글·영문, 고딕, 명조, 영문 산세리프·세리프). 기본 글꼴은 설정에서.",
            "메모 메뉴 › 마크다운 꾸밈: # 제목, **굵게**, *기울임*, `코드`, > 인용, [글](주소) 를 쓰는 대로 꾸며 보입니다.",
            "커서와 작은 말풍선이 지금 키보드의 입력 언어를 알려 줍니다: 영어 = 검은 커서와 ‘a’, 다른 언어 = 파란 커서와 그 언어의 글자 (ㄱ, あ, 中, я, ع, de …). Caps Lock 이 켜져 있으면 커서가 굵어집니다.",
        ],
    },
    Section {
        title: "꾸미기와 창",
        items: &[
            "창 색과 메모 배경색: 우클릭 메뉴의 색 동그라미, 마지막 무지개 = 다른 색 고르기. 메모 배경색은 하위 메모에도 적용.",
            "메모 메뉴 › ⇄ 다른 메모판으로 옮기기·복사: 메모를 (하위 메모와 함께) 다른 메모판 맨 아래로 옮기거나 복사합니다. 복사하면 첨부 파일도 따로 복사됩니다. 메모판 바탕은 왼쪽 위의 고른 색에서 오른쪽 아래로 갈수록 조금 어두워집니다.",
            "제목줄의 조절바 = 창 불투명도. 새 메모판은 마지막으로 정한 불투명도를 따릅니다.",
            "제목줄 맨 왼쪽 핀 = 그 메모판만 항상 위에 고정. 고정된 핀을 우클릭하거나 메모판 아무 데나 Shift+클릭(왼쪽·오른쪽)하면 잠깐 다른 창 뒤로 내려가고, 마우스가 그 자리를 벗어나고 2초 뒤 다시 맨 위로 올라옵니다.",
            "＋ 왼쪽 ^ 단추 = 제목줄 감추기 (메모판 제목줄과 펼친 메모 제목줄 모두). 남은 얇은 띠에 마우스를 대면 잠깐 보이고, 띠를 더블클릭하면 다시 늘 보입니다.",
            "창을 다른 메모판이나 화면 가장자리 가까이 놓으면 자석처럼 붙습니다 (설정에서 끄기).",
            "메모 제목줄의 작은 동그라미(또는 메모 메뉴 › 바닥 단추로 접기): 메모판 아래에 짧은 꼬리표 종이로 붙습니다. 꼬리표를 끌면 메모판에서의 순서도 바뀌고, 더블클릭하면 제자리로, 왼쪽 ▾ 로 단추 줄 접기.",
            "메모판을 접으면 제목줄 오른쪽에 메모 첫 글자 동그라미가 보이고, 누르면 그 메모로 갑니다. 접은 상태에서 ▶ 를 우클릭하면 잠시 펼쳐 보이고, 마우스가 창을 벗어나면 다시 접힙니다. 그동안 메모를 누르면 펼친 채로 남습니다.",
        ],
    },
    Section {
        title: "화면 캡처",
        items: &[
            "우클릭 메뉴 › 📷 화면 캡처…: 영역(화면 전체 · 사각 영역 · 창(누른 창을 찍음) · 직전 영역)과 시작 지연(바로·1·3·5·10초)을 정하고 시작. 고른 값은 다음에도 그대로 남습니다. 찍는 동안 메모판은 잠시 숨습니다. 녹화에서 사각 영역이나 창을 고르면, 먼저 고른 뒤 지연 시간을 셉니다.",
            "찍은 그림과 GIF 는 메모판마다 하나인 ‘캡처 모음’ 메모에 모입니다. 편집 중에 찍으면 그 메모의 커서 자리에도 같은 그림이 들어갑니다 (한쪽에서 지우면 양쪽에서 지워짐). 캡처 모음에는 썸네일이 가로로 나란히 보입니다. 누르면 파일 탐색기에서 그 폴더가 열리고(이미 열려 있으면 그 창이 앞으로), 더블클릭하면 파일이 열립니다. 우클릭 › ‘모두 지우기’는 파일까지 모두 지웁니다. 파일은 저장 폴더의 attachments/capture 에 img1_·gif1_·vid1_ 로 시작하는 이름으로 있습니다. 캡처 모음은 지울 수 없고, 캡처가 없으면 보이지 않습니다. 찍은 그림은 클립보드에도 복사됩니다.",
            "영역 고르기 중 Esc 나 우클릭 = 취소.",
            "🎞 화면 녹화…: 형식(GIF·MP4), 영역(전체·사각·직전), 초당 장수, 길이를 정하고 시작. 녹화 중 작은 표시 창의 ■ 로 일찍 멈출 수 있습니다. MP4 는 Windows 에 들어 있는 H.264 인코더를 쓰고, Linux 에서는 설치된 ffmpeg 가 있을 때 쓸 수 있습니다.",
        ],
    },
    Section {
        title: "정리와 보관",
        items: &[
            "관리 창: 메모판 목록, 메모 맵(그룹별 흐름), 타임라인(날짜별), 그룹, 휴지통, 설정.",
            "지운 메모는 휴지통에 보관되고, ‘완전히 지우기’를 해야 사라집니다.",
            "메모판 메뉴 › 마크다운으로 내보내기.",
            "설정: 언어 (17개), 로그인할 때 자동 실행, 저장 폴더 옮기기.",
        ],
    },
];

const EN: &[Section] = &[
    Section {
        title: "Basics",
        items: &[
            "Each board opens as its own borderless window on the desktop, like a sticky note.",
            "Drag the title bar to move a window. Point at any edge or corner: it blinks, and dragging it resizes the window.",
            "Right-click the title bar or an empty spot for the board menu; right-click a memo for the memo menu.",
            "Memos link as parents and children to form a flow. Drag a memo's title row to reorder it.",
            "Click the tray icon to bring the boards to the front. The tray menu has new board, manager, bring all boards onto the screen, and quit.",
        ],
    },
    Section {
        title: "Writing",
        items: &[
            "Click the text to edit right there. The first line is the title.",
            "Start a line with - * + = and a space for a list (•); with ` ' ; and a space for a to-do box (☐/☑).",
            "Enter = new item (Shift+Enter too by default; Settings can make it a line break inside the item), Tab / Shift+Tab = indent / outdent. Esc = stop editing.",
            "Delete at the end of an item, or Backspace at the start of the next one, joins the two items (the bullet is dropped). Shift+Tab at the start of a top-level item turns it into plain text.",
            "Paste images with Ctrl+V and drop files onto a board. Write @img1 or @file1 in the text to quote one.",
            "Click a picture in the text to see it larger; right-click it for the attachment menu (copy, open, open folder, delete). While editing, drag a picture to move it.",
            "Right-click while editing for bold, italic, text colour and size, and cut/copy/paste. Ctrl+B bold, Ctrl+I italic.",
            "Memo menu › Font (monospace Korean or Latin, Gothic, Myeongjo, Latin sans or serif). The default font is in Settings.",
            "Memo menu › Markdown styling: # headings, **bold**, *italic*, `code`, > quotes and [text](url) are styled as you type.",
            "The cursor and a small bubble show the current keyboard language: English = black cursor and ‘a’, other languages = blue cursor and a sign of the language (ㄱ, あ, 中, я, ع, de …). With Caps Lock on, the cursor is thicker.",
        ],
    },
    Section {
        title: "Look and windows",
        items: &[
            "Window colour and memo background: colour dots in the right-click menu; the rainbow dot picks any colour. A memo's background also applies to its sub-memos.",
            "Memo menu › ⇄ Move or copy to another board: moves or copies the memo (with its sub-memos) to the bottom of another board. A copy gets its own copies of the attached files. The board background darkens slightly from the chosen colour at the top left toward the bottom right.",
            "The slider in the title bar sets window opacity. New boards take the opacity you set last.",
            "The pin at the far left of the title bar keeps that board on top. Right-click a set pin, or Shift+click anywhere on the board (either button), to send it behind other windows for a moment; it comes back on top 2 seconds after the mouse leaves its area.",
            "The ^ button left of ＋ hides a title bar (the board's, or an expanded memo's). Hover the thin strip left behind to peek; double-click it to show the title bar again.",
            "Windows snap to other boards and screen edges when dropped close by (can be turned off in Settings).",
            "The small circle in a memo's title row (or Memo menu › Dock as a button) turns the memo into a small paper tag at the bottom of the board. Dragging tags also reorders the memos on the board; double-click a tag to put it back; ▾ on the left hides the row.",
            "A collapsed board shows a circle with each memo's first letter; click one to jump to that memo. Right-click ▶ to peek inside: the board folds again when the mouse leaves, or stays open if you click a memo.",
        ],
    },
    Section {
        title: "Screen capture",
        items: &[
            "Right-click menu › 📷 Capture screen…: choose the area (whole screen, rectangle, a window you click, or the last area) and the start delay (now, 1, 3, 5 or 10 s), then start. Your choices are kept for next time. Boards hide while the screen is captured. When recording an area or window, you pick it first and then the delay counts down.",
            "Captures and GIFs collect in one ‘Captures’ memo per board. Taken while editing, the picture also goes in at the cursor of that memo (deleting it in one place removes it from both). Captures shows thumbnails side by side: click one to show it in its folder (an Explorer window already open there comes to the front), double-click to open the file. Right-click › ‘Delete all’ deletes the files too. Files are in attachments/capture in the data folder, with names starting img1_, gif1_ or vid1_. The Captures memo cannot be deleted and is hidden while empty. Captures are also copied to the clipboard.",
            "🎞 Record screen…: choose the format (GIF or MP4), area (whole screen, rectangle, last area), frames per second and length, then start. ■ in the small recording box stops early. MP4 uses the H.264 encoder built into Windows; on Linux it works when ffmpeg is installed.",
            "While selecting a region, Esc or right-click cancels.",
        ],
    },
    Section {
        title: "Organising and keeping",
        items: &[
            "Manager: boards, memo map (flows by group), timeline (by date), groups, trash and settings.",
            "Deleted memos stay in the trash until you use ‘Delete permanently’.",
            "Board menu › Export as Markdown.",
            "Settings: language (17 languages), start at sign-in, moving the data folder.",
        ],
    },
];

const JA: &[Section] = &[
    Section {
        title: "基本",
        items: &[
            "ボードごとに、枠のないメモウィンドウが画面に 1 つずつ開きます (付箋のように)。",
            "タイトルバーをドラッグするとウィンドウが動きます。四辺や四隅にマウスを当てるとその辺が点滅し、ドラッグで大きさが変わります。",
            "タイトルバーか空いた所を右クリックするとボードのメニュー、メモを右クリックするとメモのメニューが出ます。",
            "メモは親・子でつながり、1 つの流れになります。メモのタイトル行をドラッグして順序を変えます。",
            "トレイアイコンをクリックするとボードが前面に出ます。トレイメニュー: 新しいボード、管理ウィンドウ、ボードをすべて画面内に集める、終了。",
        ],
    },
    Section {
        title: "書く",
        items: &[
            "本文をクリックするとその場で編集できます。いちばん上の行がタイトルです。",
            "行頭に - * + = と空白 → 箇条書き (•)。` ' ; と空白 → チェックボックス (☐/☑)。",
            "Enter = 新しい項目 (Shift+Enter も既定では新しい項目。設定で「項目内の改行」に変えられます)、Tab / Shift+Tab = 段を下げる/上げる。Esc = 入力を終える。",
            "項目の最後で Delete、または次の項目の先頭で Backspace = 2 つの項目をつなぐ (行頭記号は消えます)。最上段の先頭で Shift+Tab = 普通の文に。",
            "画像は Ctrl+V で貼り付け、ファイルはドラッグ&ドロップ。本文に @img1、@file1 のように書くと引用になります。",
            "本文中の画像をクリックすると大きく表示、右クリックで添付メニュー (コピー、開く、フォルダーを開く、削除)。編集中は画像をドラッグして位置を移せます。",
            "編集中の右クリック = 太字・斜体・文字色・サイズ、切り取り・コピー・貼り付け。Ctrl+B 太字、Ctrl+I 斜体。",
            "メモのメニュー › フォント (等幅 ハングル・英字、ゴシック、明朝、英字サンセリフ・セリフ)。既定のフォントは設定で。",
            "メモのメニュー › Markdown 書式: # 見出し、**太字**、*斜体*、`コード`、> 引用、[文字](URL) が入力どおりに装飾されます。",
            "カーソルと小さな吹き出しが今のキーボードの入力言語を示します: 英語 = 黒いカーソルと ‘a’、ほかの言語 = 青いカーソルとその言語の文字 (ㄱ、あ、中、я、ع、de …)。Caps Lock がオンのときはカーソルが太くなります。",
        ],
    },
    Section {
        title: "見た目とウィンドウ",
        items: &[
            "ウィンドウの色とメモの背景色: 右クリックメニューの色の丸。最後の虹色 = ほかの色を選ぶ。メモの背景色は下位メモにも付きます。",
            "メモメニュー › ⇄ 他のボードへ移動・コピー: メモを (下位メモごと) 他のボードの一番下へ移動またはコピーします。コピーすると添付ファイルも別にコピーされます。ボードの背景は左上の選んだ色から右下へ少しずつ暗くなります。",
            "タイトルバーのスライダー = ウィンドウの不透明度。新しいボードは最後に決めた不透明度になります。",
            "タイトルバー左端のピン = そのボードだけ常に手前に固定。固定中のピンを右クリックするか、ボードのどこでも Shift+クリック (左右どちらでも) すると一時的に他のウィンドウの後ろに下がり、マウスがその範囲から出て2秒後に最前面に戻ります。",
            "＋ の左の ^ ボタン = タイトルバーを隠す (ボードのもの、広げたメモのもの)。残った細い帯にマウスを当てると一時的に見え、帯をダブルクリックすると常に表示に戻ります。",
            "ほかのボードや画面の端の近くに置くと磁石のように吸い付きます (設定で切れます)。",
            "メモのタイトル行の小さな丸 (またはメモのメニュー › ボタンにしてしまう): ボードの下に小さな札として付きます。札をドラッグするとボード上の順序も変わり、ダブルクリックで元の場所へ、左の ▾ で札の列をたたみます。",
            "ボードを折りたたむと、タイトルバーの右に各メモの最初の文字の丸が出て、押すとそのメモへ移ります。▶ を右クリックすると一時的に広がり、マウスが外に出るとまた折りたたまれます。その間にメモを押すと広げたままになります。",
        ],
    },
    Section {
        title: "画面キャプチャ",
        items: &[
            "右クリックメニュー › 📷 画面をキャプチャ…: 範囲 (全体・四角形・クリックしたウィンドウ・前回) と開始までの待ち (すぐ・1・3・5・10 秒) を決めて開始。選んだ内容は次回も残ります。撮影中はボードが一時的に隠れます。録画で範囲やウィンドウを選ぶときは、先に選んでから待ち時間を数えます。",
            "撮った画像と GIF はボードごとに 1 つの「キャプチャ集」メモに集まります。編集中に撮ると、そのメモのカーソル位置にも同じ画像が入ります (片方で削除すると両方から消えます)。キャプチャ集にはサムネイルが横に並びます。クリックするとエクスプローラーでそのフォルダーを表示し (すでに開いていればそのウィンドウを前面に)、ダブルクリックでファイルを開きます。右クリック ›「すべて削除」はファイルも削除します。ファイルは保存フォルダーの attachments/capture に img1_・gif1_・vid1_ で始まる名前で入ります。キャプチャ集は削除できず、キャプチャがないときは表示されません。撮った画像はクリップボードにもコピーされます。",
            "範囲を選んでいる間、Esc か右クリック = 取り消し。",
            "🎞 画面を録画…: 形式 (GIF・MP4)、範囲 (全体・四角形・前回)、1 秒あたりのコマ数、長さを決めて開始。録画中は小さな表示の ■ で早めに止められます。MP4 は Windows 内蔵の H.264 エンコーダーを使い、Linux では ffmpeg がインストールされていれば使えます。",
        ],
    },
    Section {
        title: "整理と保管",
        items: &[
            "管理ウィンドウ: ボード一覧、メモマップ (グループごとの流れ)、タイムライン (日付順)、グループ、ごみ箱、設定。",
            "削除したメモはごみ箱に残り、「完全に削除」すると消えます。",
            "ボードのメニュー › Markdown で書き出し。",
            "設定: 言語 (17 言語)、ログイン時に自動起動、保存フォルダーの移動。",
        ],
    },
];

const ZH: &[Section] = &[
    Section {
        title: "基本",
        items: &[
            "每个便签板都会在屏幕上打开一个无边框的便签窗口 (就像便利贴)。",
            "拖动标题栏可移动窗口。把鼠标移到四条边或四个角上,该边会闪烁,拖动即可改变大小。",
            "右键点击标题栏或空白处打开便签板菜单,右键点击便签打开便签菜单。",
            "便签以上下级相连,形成一条流程。拖动便签的标题行可调整顺序。",
            "点击托盘图标可把便签板带到最前。托盘菜单: 新建便签板、管理窗口、将所有便签板收回屏幕内、退出。",
        ],
    },
    Section {
        title: "书写",
        items: &[
            "点击正文即可就地编辑。第一行是标题。",
            "行首输入 - * + = 加空格 → 列表 (•)。` ' ; 加空格 → 待办复选框 (☐/☑)。",
            "Enter = 新项目 (Shift+Enter 默认也是新项目,可在设置中改为“项目内换行”),Tab / Shift+Tab = 降级/升级。Esc = 结束输入。",
            "在项目末尾按 Delete,或在下一项目开头按 Backspace = 合并两个项目 (项目符号会去掉)。在最上级开头按 Shift+Tab = 变为普通文字。",
            "图片用 Ctrl+V 粘贴,文件直接拖放。在正文中写 @img1、@file1 即可引用。",
            "点击正文中的图片可放大查看,右键打开附件菜单 (复制、打开、打开文件夹、删除)。编辑时可拖动图片改变位置。",
            "编辑时右键 = 粗体、斜体、文字颜色、大小,以及剪切、复制、粘贴。Ctrl+B 粗体,Ctrl+I 斜体。",
            "便签菜单 › 字体 (等宽 韩文/英文、黑体、宋体、英文无衬线/衬线)。默认字体在设置中。",
            "便签菜单 › Markdown 格式: # 标题、**粗体**、*斜体*、`代码`、> 引用、[文字](网址) 会按输入即时显示样式。",
            "光标和小气泡会显示当前键盘的输入语言: 英语 = 黑色光标和 ‘a’,其他语言 = 蓝色光标和该语言的文字 (ㄱ、あ、中、я、ع、de …)。打开 Caps Lock 时光标会变粗。",
        ],
    },
    Section {
        title: "外观与窗口",
        items: &[
            "窗口颜色和便签背景色: 右键菜单中的色点,最后的彩虹 = 选择其他颜色。便签背景色也会应用到下级便签。",
            "便签菜单 › ⇄ 移动或复制到其他便签板: 把便签 (连同下级便签) 移动或复制到其他便签板的最下面。复制时附件也会另外复制。便签板背景从左上的所选颜色向右下逐渐变暗。",
            "标题栏中的滑块 = 窗口不透明度。新便签板沿用最后设定的不透明度。",
            "标题栏最左边的图钉 = 只把这个便签板置顶。右键点击已固定的图钉,或在便签板任意处 Shift+点击 (左右键均可),便签板会暂时退到其他窗口后面,鼠标离开该区域 2 秒后重新置顶。",
            "＋ 左边的 ^ 按钮 = 隐藏标题栏 (便签板的或展开便签的)。把鼠标移到剩下的细条上会暂时显示,双击细条则恢复一直显示。",
            "把窗口放到其他便签板或屏幕边缘附近时会像磁铁一样吸附 (可在设置中关闭)。",
            "便签标题行中的小圆圈 (或便签菜单 › 收成按钮): 便签变成便签板底部的小标签。拖动标签也会改变便签板上的顺序,双击放回原处,左边的 ▾ 折叠标签行。",
            "折叠便签板后,标题栏右侧会显示各便签首字的圆圈,点击即可跳到该便签。右键点击 ▶ 可暂时展开,鼠标离开后自动收起;期间点击便签则保持展开。",
        ],
    },
    Section {
        title: "截图",
        items: &[
            "右键菜单 › 📷 屏幕截图…: 选择区域 (整个屏幕、矩形、点击的窗口、上次区域) 和开始前等待 (立即、1、3、5、10 秒) 后开始。所选设置下次仍保留。截图时便签板会暂时隐藏。录制时选择区域或窗口,会先选择再开始倒计时。",
            "截图和 GIF 都集中在每个便签板唯一的“截图集”便签中。编辑时截图,同一张图片也会放在该便签的光标处 (在一处删除,两处都会删除)。截图集以缩略图横向排列。单击在资源管理器中显示所在文件夹 (已打开则将该窗口置前),双击打开文件。右键 ›“全部删除”会连文件一起删除。文件保存在数据文件夹的 attachments/capture 中,文件名以 img1_、gif1_、vid1_ 开头。截图集不能删除,没有截图时不显示。截图也会复制到剪贴板。",
            "选择区域时按 Esc 或右键 = 取消。",
            "🎞 录制屏幕…: 选择格式 (GIF、MP4)、区域 (全屏、矩形、上次)、每秒帧数和时长后开始。录制中可用小提示窗口的 ■ 提前停止。MP4 使用 Windows 内置的 H.264 编码器;在 Linux 上需安装 ffmpeg。",
        ],
    },
    Section {
        title: "整理与保存",
        items: &[
            "管理窗口: 便签板列表、便签地图 (按分组的流程)、时间线 (按日期)、分组、回收站、设置。",
            "删除的便签保存在回收站,执行“永久删除”后才会消失。",
            "便签板菜单 › 导出为 Markdown。",
            "设置: 语言 (17 种)、登录时自动启动、移动保存文件夹。",
        ],
    },
];

const ES: &[Section] = &[
    Section {
        title: "Lo básico",
        items: &[
            "Cada tablero se abre como su propia ventana sin bordes en el escritorio, como una nota adhesiva.",
            "Arrastra la barra de título para mover una ventana. Apunta a un borde o una esquina: parpadea, y al arrastrarlo cambia el tamaño.",
            "Clic derecho en la barra de título o en un espacio vacío para el menú del tablero; clic derecho en una nota para el menú de la nota.",
            "Las notas se enlazan como padres e hijas y forman un flujo. Arrastra la fila de título de una nota para reordenarla.",
            "Haz clic en el icono de la bandeja para traer los tableros al frente. Su menú tiene tablero nuevo, administrador, traer todos los tableros a la pantalla y salir.",
        ],
    },
    Section {
        title: "Escribir",
        items: &[
            "Haz clic en el texto para editarlo ahí mismo. La primera línea es el título.",
            "Empieza una línea con - * + = y un espacio para una lista (•); con ` ' ; y un espacio para una casilla de tarea (☐/☑).",
            "Enter = nuevo elemento (Shift+Enter también, por defecto; en Ajustes puede ser un salto de línea dentro del elemento), Tab / Shift+Tab = bajar / subir de nivel. Esc = terminar de escribir.",
            "Supr al final de un elemento, o Retroceso al principio del siguiente, une los dos (la viñeta desaparece). Shift+Tab al principio de un elemento de primer nivel lo convierte en texto normal.",
            "Pega imágenes con Ctrl+V y suelta archivos sobre un tablero. Escribe @img1 o @file1 en el texto para citarlos.",
            "Haz clic en una imagen del texto para verla más grande; clic derecho para el menú del adjunto (copiar, abrir, abrir carpeta, borrar). Al editar, arrastra una imagen para moverla.",
            "Clic derecho al editar: negrita, cursiva, color y tamaño del texto, y cortar/copiar/pegar. Ctrl+B negrita, Ctrl+I cursiva.",
            "Menú de la nota › Fuente (monoespaciada coreana o latina, gótica, Myeongjo, sans o serif latinas). La fuente predeterminada está en Ajustes.",
            "Menú de la nota › Formato Markdown: # títulos, **negrita**, *cursiva*, `código`, > citas y [texto](url) se ven con formato mientras escribes.",
            "El cursor y una burbuja pequeña muestran el idioma actual del teclado: inglés = cursor negro y ‘a’, otros idiomas = cursor azul y un signo del idioma (ㄱ, あ, 中, я, ع, de …). Con Bloq Mayús, el cursor es más grueso.",
        ],
    },
    Section {
        title: "Aspecto y ventanas",
        items: &[
            "Color de la ventana y fondo de la nota: puntos de color en el menú contextual; el punto arcoíris elige cualquier color. El fondo de una nota se aplica también a sus subnotas.",
            "Menú de la nota › ⇄ Mover o copiar a otro tablero: mueve o copia la nota (con sus subnotas) al final de otro tablero. La copia lleva sus propias copias de los archivos adjuntos. El fondo del tablero se oscurece un poco desde el color elegido arriba a la izquierda hacia abajo a la derecha.",
            "El control deslizante de la barra de título ajusta la opacidad. Los tableros nuevos toman la última opacidad que elegiste.",
            "El alfiler a la izquierda de la barra de título mantiene ese tablero encima. Clic derecho en un alfiler fijado, o Mayús+clic (cualquier botón) en cualquier parte del tablero, lo envía detrás de otras ventanas por un momento; vuelve arriba 2 segundos después de que el ratón salga de su zona.",
            "El botón ^ a la izquierda de ＋ oculta una barra de título (del tablero o de una nota expandida). Apunta a la franja fina que queda para verla un momento; doble clic en ella para mostrarla siempre.",
            "Las ventanas se imantan a otros tableros y a los bordes de la pantalla al soltarlas cerca (se puede desactivar en Ajustes).",
            "El circulito en la fila de título de una nota (o Menú de la nota › Convertir en botón) la convierte en una etiqueta de papel al pie del tablero. Arrastrar etiquetas también reordena las notas del tablero; doble clic devuelve la nota a su sitio; ▾ a la izquierda oculta la fila.",
            "Un tablero contraído muestra un círculo con la primera letra de cada nota; haz clic para ir a esa nota. Clic derecho en ▶ para verlo un momento: se pliega al salir el ratón, o queda abierto si haces clic en una nota.",
        ],
    },
    Section {
        title: "Captura de pantalla",
        items: &[
            "Menú contextual › 📷 Capturar pantalla…: elige la zona (pantalla completa, rectángulo, la ventana en la que hagas clic o la última zona) y la espera (ya, 1, 3, 5 o 10 s), y empieza. Lo elegido se conserva para la próxima vez. Los tableros se ocultan mientras se captura. Al grabar una zona o ventana, primero la eliges y luego corre el retardo.",
            "Las capturas y los GIF se reúnen en una nota ‘Capturas’ por tablero. Si capturas al editar, la imagen también entra en el cursor de esa nota (al borrarla en un sitio desaparece de ambos). Capturas muestra miniaturas en fila: un clic muestra su carpeta en el Explorador (si ya está abierta, trae esa ventana al frente); doble clic abre el archivo. Clic derecho › ‘Eliminar todo’ borra también los archivos. Están en attachments/capture, dentro de la carpeta de datos, con nombres que empiezan por img1_, gif1_ o vid1_. La nota Capturas no se puede borrar y se oculta mientras está vacía. Las capturas también se copian al portapapeles.",
            "🎞 Grabar pantalla…: elige el formato (GIF o MP4), la zona (pantalla completa, rectángulo, última zona), fotogramas por segundo y duración, y empieza. ■ en el cuadro de grabación detiene antes. MP4 usa el codificador H.264 incluido en Windows; en Linux funciona si ffmpeg está instalado.",
            "Al elegir una zona, Esc o clic derecho cancela.",
        ],
    },
    Section {
        title: "Organizar y guardar",
        items: &[
            "Administrador: tableros, mapa de notas (flujos por grupo), cronología (por fecha), grupos, papelera y ajustes.",
            "Las notas borradas quedan en la papelera hasta que usas ‘Borrar para siempre’.",
            "Menú del tablero › Exportar como Markdown.",
            "Ajustes: idioma (17 idiomas), iniciar al iniciar sesión, mover la carpeta de datos.",
        ],
    },
];

const KEYS_KO: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · 빈 곳 더블클릭", "새 메모"),
    ("Enter", "고른 메모 편집"),
    ("Ctrl+S · Ctrl+Enter", "등록하고 닫기"),
    ("Ctrl+Shift+Enter", "등록하고 닫은 뒤 메모판 접기"),
    ("F2", "메모판 이름 바꾸기"),
    ("제목줄 더블클릭", "메모판 접기/펼치기"),
    ("Shift+클릭", "맨 위에 고정된 메모판을 잠깐 뒤로 내리기"),
    ("Ctrl+C / X / V / A / Z", "복사 / 잘라내기 / 붙여넣기 / 모두 선택 / 되돌리기"),
    ("Ctrl+B / Ctrl+I", "굵게 / 기울임"),
    ("Esc", "입력 끝내기, 메뉴·창 닫기, 이름 바꾸기·캡처 취소"),
    ("F1", "이 설명 창"),
];

const KEYS_EN: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · double-click empty space", "new memo"),
    ("Enter", "edit the selected memo"),
    ("Ctrl+S · Ctrl+Enter", "save and close"),
    ("Ctrl+Shift+Enter", "save, close and collapse the board"),
    ("F2", "rename the board"),
    ("double-click the title bar", "collapse/expand the board"),
    ("Shift+click", "send a pinned board back for a moment"),
    ("Ctrl+C / X / V / A / Z", "copy / cut / paste / select all / undo"),
    ("Ctrl+B / Ctrl+I", "bold / italic"),
    ("Esc", "stop editing, close menu or window, cancel renaming or capture"),
    ("F1", "this help"),
];

const KEYS_JA: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · 空いた所をダブルクリック", "新しいメモ"),
    ("Enter", "選んだメモを編集"),
    ("Ctrl+S · Ctrl+Enter", "保存して閉じる"),
    ("Ctrl+Shift+Enter", "保存して閉じ、ボードを折りたたむ"),
    ("F2", "ボード名を変更"),
    ("タイトルバーをダブルクリック", "ボードを折りたたむ/広げる"),
    ("Shift+クリック", "最前面に固定したボードを一時的に背面へ"),
    ("Ctrl+C / X / V / A / Z", "コピー / 切り取り / 貼り付け / すべて選択 / 元に戻す"),
    ("Ctrl+B / Ctrl+I", "太字 / 斜体"),
    ("Esc", "入力を終える、メニュー・ウィンドウを閉じる、名前の変更・キャプチャの取り消し"),
    ("F1", "この説明"),
];

const KEYS_ZH: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · 双击空白处", "新建便签"),
    ("Enter", "编辑所选便签"),
    ("Ctrl+S · Ctrl+Enter", "保存并关闭"),
    ("Ctrl+Shift+Enter", "保存、关闭并折叠便签板"),
    ("F2", "重命名便签板"),
    ("双击标题栏", "折叠/展开便签板"),
    ("Shift+点击", "将置顶的便签板暂时放到后面"),
    ("Ctrl+C / X / V / A / Z", "复制 / 剪切 / 粘贴 / 全选 / 撤销"),
    ("Ctrl+B / Ctrl+I", "粗体 / 斜体"),
    ("Esc", "结束输入、关闭菜单或窗口、取消重命名或截图"),
    ("F1", "本说明"),
];

const KEYS_ES: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · doble clic en un espacio vacío", "nota nueva"),
    ("Enter", "editar la nota elegida"),
    ("Ctrl+S · Ctrl+Enter", "guardar y cerrar"),
    ("Ctrl+Shift+Enter", "guardar, cerrar y contraer el tablero"),
    ("F2", "renombrar el tablero"),
    ("doble clic en la barra de título", "contraer/expandir el tablero"),
    ("Mayús+clic", "enviar atrás un momento un tablero fijado"),
    ("Ctrl+C / X / V / A / Z", "copiar / cortar / pegar / seleccionar todo / deshacer"),
    ("Ctrl+B / Ctrl+I", "negrita / cursiva"),
    ("Esc", "terminar de escribir, cerrar menú o ventana, cancelar el cambio de nombre o la captura"),
    ("F1", "esta ayuda"),
];

/// Fixed texts of the help window (per language)
pub struct Ui {
    pub title: &'static str,
    pub keys: &'static str,
    pub data: &'static str,
    pub saved_at: &'static str,
    pub backup: &'static str,
    pub license: &'static str,
    pub close: &'static str,
}

fn texts(l: crate::i18n::Lang) -> (&'static [Section], &'static [(&'static str, &'static str)], Ui) {
    use crate::i18n::Lang;
    match l {
        Lang::Ko => (KO, KEYS_KO, Ui { title: "matdol memo 설명", keys: "단축키", data: "데이터", saved_at: "저장 위치", backup: "하루 한 번 자동 백업 (최근 14개 보관). 예전 버전이 저장한 파일도 그대로 읽힙니다.", license: "MIT 라이선스", close: "닫기" }),
        Lang::En => (EN, KEYS_EN, Ui { title: "matdol memo — Help", keys: "Keys", data: "Your data", saved_at: "Saved at", backup: "A backup is made once a day (last 14 kept). Files saved by older versions keep loading.", license: "MIT License", close: "Close" }),
        Lang::Ja => (JA, KEYS_JA, Ui { title: "matdol memo — 説明", keys: "ショートカット", data: "データ", saved_at: "保存場所", backup: "1 日 1 回自動でバックアップします (最新 14 個を保管)。古いバージョンで保存したファイルもそのまま読めます。", license: "MIT ライセンス", close: "閉じる" }),
        Lang::Zh => (ZH, KEYS_ZH, Ui { title: "matdol memo — 说明", keys: "快捷键", data: "数据", saved_at: "保存位置", backup: "每天自动备份一次 (保留最近 14 份)。旧版本保存的文件也能照常读取。", license: "MIT 许可证", close: "关闭" }),
        Lang::Es => (ES, KEYS_ES, Ui { title: "matdol memo — Ayuda", keys: "Atajos", data: "Tus datos", saved_at: "Se guarda en", backup: "Se hace una copia de seguridad al día (se guardan las 14 últimas). Los archivos de versiones anteriores se siguen leyendo.", license: "Licencia MIT", close: "Cerrar" }),
        Lang::ZhTw => (crate::help_tw::SECTIONS, crate::help_tw::KEYS, crate::help_tw::UI),
        Lang::Fr => (crate::help_fr::SECTIONS, crate::help_fr::KEYS, crate::help_fr::UI),
        Lang::De => (crate::help_de::SECTIONS, crate::help_de::KEYS, crate::help_de::UI),
        Lang::It => (crate::help_it::SECTIONS, crate::help_it::KEYS, crate::help_it::UI),
        Lang::Pt => (crate::help_pt::SECTIONS, crate::help_pt::KEYS, crate::help_pt::UI),
        Lang::Ru => (crate::help_ru::SECTIONS, crate::help_ru::KEYS, crate::help_ru::UI),
        Lang::Tr => (crate::help_tr::SECTIONS, crate::help_tr::KEYS, crate::help_tr::UI),
        Lang::Vi => (crate::help_vi::SECTIONS, crate::help_vi::KEYS, crate::help_vi::UI),
        Lang::Th => (crate::help_th::SECTIONS, crate::help_th::KEYS, crate::help_th::UI),
        Lang::Id => (crate::help_id::SECTIONS, crate::help_id::KEYS, crate::help_id::UI),
        Lang::Hi => (crate::help_hi::SECTIONS, crate::help_hi::KEYS, crate::help_hi::UI),
        Lang::Ar => (crate::help_ar::SECTIONS, crate::help_ar::KEYS, crate::help_ar::UI),
    }
}

impl Help {
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.focus = self.open;
        if self.open {
            self.to_top = true;
            self.t0 = Instant::now();
            self.milk = Milk::new();
        }
    }

    pub fn show_open(&mut self) {
        if !self.open {
            self.to_top = true;
            self.t0 = Instant::now();
            self.milk = Milk::new();
        }
        self.open = true;
        self.focus = true;
    }

    /// Millstone frames: the originals (256px) pre-scaled to the actual pixel size on screen (same method as the original matdol app).
    /// No scaling while drawing, so the frames do not jitter
    fn texture(&mut self, ctx: &egui::Context, px: u32) -> Option<egui::TextureHandle> {
        if self.tex.is_none() || self.tex_px != px {
            let sheet = image::load_from_memory_with_format(MILL_PNG, image::ImageFormat::Png).ok()?.to_rgba8();
            let src = sheet.width() / COLS as u32;
            let rows = FRAMES.div_ceil(COLS) as u32;
            let mut out = image::RgbaImage::new(px * COLS as u32, px * rows);
            for k in 0..FRAMES as u32 {
                let (cx, cy) = (k % COLS as u32, k / COLS as u32);
                let f = image::imageops::crop_imm(&sheet, cx * src, cy * src, src, src).to_image();
                let f = if px == src { f } else { image::imageops::resize(&f, px, px, image::imageops::FilterType::Lanczos3) };
                image::imageops::replace(&mut out, &f, (cx * px) as i64, (cy * px) as i64);
            }
            let ci = egui::ColorImage::from_rgba_unmultiplied([out.width() as usize, out.height() as usize], out.as_raw());
            // Drawn 1:1, so nearest-pixel sampling (no blur)
            self.tex = Some(ctx.load_texture("mill_sheet", ci, egui::TextureOptions::NEAREST));
            self.tex_px = px;
        }
        self.tex.clone()
    }

    /// open_url: opens an address in the browser, data_path: shown data location
    /// sizes: window size memory (returns true if changed → save)
    pub fn window(&mut self, ctx: &egui::Context, data_path: &str, open_url: fn(&str), sizes: &mut std::collections::BTreeMap<String, [f32; 2]>) -> bool {
        if !self.open {
            return false;
        }
        let mut size_changed = false;
        let (sections, keys, t) = texts(crate::i18n::lang());
        let title = t.title;
        // So foreign characters in the help text (ㄱ, あ, ع ...) do not show as □
        if self.glyphs != Some(crate::i18n::lang()) && !crate::fonts::ensure_text(ctx, sections.iter().flat_map(|s| s.items.iter().copied())) {
            self.glyphs = Some(crate::i18n::lang());
        }
        // Always start from the top when opened (not where it was last read)
        let to_top = std::mem::take(&mut self.to_top);
        let builder = egui::ViewportBuilder::default()
            .with_title(title)
            .with_decorations(false)
            // The size is set only once on opening (setting it every frame fights the user's drag and the border jitters)
            .with_inner_size(*self.init_size.get_or_insert_with(|| crate::chrome::first_size(ctx, sizes, "help", [600.0, 726.0])))
            .with_min_inner_size([420.0, 360.0])
            .with_icon(crate::tray::app_icon_data());
        if self.ppp <= 0.0 {
            self.ppp = ctx.pixels_per_point();
        }
        // The 112pt millstone cell in actual pixels of this window
        let tex = self.texture(ctx, (112.0 * self.ppp).round() as u32);
        let mut ppp_now = self.ppp;
        let mut close = false;
        let focus = std::mem::take(&mut self.focus);
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        // Rotation: accumulate the angle so speed changes stay smooth (faster on hover)
        self.phase = (self.phase + dt * if self.fast { 3.0 } else { 1.0 } / TURN).fract();
        let phase = self.phase;
        let mut fast = false;
        let milk = &mut self.milk;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("help"), builder, |ui, _| {
            let vctx = ui.ctx().clone();
            ppp_now = vctx.pixels_per_point();
            if focus {
                vctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            if vctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::F1)) {
                close = true;
            }
            // Pale blue-gray background so the cream-colored soy milk stands out
            let paper = Color32::from_rgb(208, 216, 226);
            let ink = Color32::from_rgb(28, 36, 48);
            let soft = Color32::from_rgb(84, 98, 116);
            let accent = Color32::from_rgb(34, 70, 120);
            if crate::chrome::title_bar(ui, egui::Id::new("help"), title, Color32::from_rgb(194, 204, 217), ink) {
                close = true;
            }
            egui::CentralPanel::default().frame(egui::Frame::new().fill(paper).inner_margin(egui::Margin { left: 22, right: 18, top: 10, bottom: 12 })).show(ui, |ui| {
                ui.style_mut().visuals.override_text_color = Some(ink);
                // The box where the soy milk collects = the whole window; the pool is drawn behind the text
                milk.bx = ui.ctx().content_rect();
                milk.step(dt);
                milk.paint_pool(ui.painter());
                // ---- Header: millstone + name
                let mut ver_y = 0.0;
                ui.horizontal(|ui| {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(112.0), egui::Sense::click());
                    if let Some(t) = &tex {
                        // Spins faster on hover
                        fast = resp.hovered();
                        // Drawn 1:1 on actual pixel boundaries
                        let ppp = ui.ctx().pixels_per_point();
                        let snapped = egui::Rect::from_min_size(egui::pos2((r.min.x * ppp).round() / ppp, (r.min.y * ppp).round() / ppp), Vec2::splat(t.size()[1] as f32 / FRAMES.div_ceil(COLS) as f32 / ppp));
                        let k = ((phase * FRAMES as f32) as usize) % FRAMES;
                        let rows = FRAMES.div_ceil(COLS);
                        let (cx, cy) = ((k % COLS) as f32, (k / COLS) as f32);
                        let uv = egui::Rect::from_min_size(egui::pos2(cx / COLS as f32, cy / rows as f32), Vec2::new(1.0 / COLS as f32, 1.0 / rows as f32));
                        ui.painter().image(t.id(), snapped, uv, Color32::WHITE);
                    }
                    let k = r.width() / 128.0;
                    milk.tips = MILL_TIPS.iter().map(|(x, y)| r.min + Vec2::new(x * k, y * k)).collect();
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.add_space(30.0);
                        // Two fonts in one line of text so the baselines align
                        let mut job = egui::text::LayoutJob::default();
                        let fmt = |font: FontId, color: Color32| egui::TextFormat { font_id: font, color, valign: egui::Align::BOTTOM, ..Default::default() };
                        job.append("matdol", 0.0, fmt(FontId::new(26.0, FontFamily::Name("bold".into())), accent));
                        job.append("memo", 6.0, fmt(FontId::new(26.0, FontFamily::Proportional), Color32::from_rgb(70, 110, 160)));
                        ui.label(job);
                        ver_y = ui.label(RichText::new(format!("ver. {}", env!("CARGO_PKG_VERSION"))).size(11.0).color(soft)).rect.center().y;
                    });
                });
                // GitHub ↗: small pill button at the right end, at version line height (faint until hovered, opens the browser only on click)
                {
                    let font = FontId::new(10.5, FontFamily::Proportional);
                    let galley = ui.painter().layout_no_wrap("GitHub ↗".into(), font, Color32::from_rgb(31, 95, 191));
                    let size = galley.size() + Vec2::new(14.0, 2.0);
                    let rect = egui::Rect::from_min_size(egui::pos2(ui.max_rect().right() - size.x - 2.0, ver_y - size.y / 2.0), size);
                    let resp = ui.interact(rect, egui::Id::new("help_github"), egui::Sense::click());
                    let a = if resp.hovered() { 1.0 } else { 0.55 };
                    let p = ui.painter();
                    p.rect(rect, size.y / 2.0, accent.gamma_multiply(0.14 * a), egui::Stroke::new(1.0, accent.gamma_multiply(0.45 * a)), egui::StrokeKind::Inside);
                    p.galley_with_override_text_color(rect.min + Vec2::new(7.0, 1.0), galley, Color32::from_rgb(31, 95, 191).gamma_multiply(a));
                    if resp.clicked() {
                        open_url(GITHUB_URL);
                    }
                    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(GITHUB_URL);
                }
                ui.add_space(4.0);
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
                ui.painter().hline(r.x_range(), r.center().y, egui::Stroke::new(1.0, Color32::from_rgb(170, 182, 198)));
                ui.add_space(4.0);
                // ---- Body
                let mut sa = egui::ScrollArea::vertical().id_salt("help_body").auto_shrink([false, false]).max_height(ui.available_height() - 40.0);
                if to_top {
                    sa = sa.vertical_scroll_offset(0.0);
                }
                // Arabic: bullet and text from the right
                let rtl = crate::i18n::lang() == crate::i18n::Lang::Ar;
                let side = if rtl { egui::Align::Max } else { egui::Align::Min };
                let line = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
                    if rtl {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| add(ui));
                    } else {
                        ui.horizontal_top(|ui| add(ui));
                    }
                };
                sa.show(ui, |ui| {
                    for s in sections {
                        ui.add_space(6.0);
                        line(ui, &mut |ui| {
                            ui.label(RichText::new(s.title).font(FontId::new(15.0, FontFamily::Name("bold".into()))).color(accent));
                        });
                        ui.add_space(2.0);
                        for it in s.items {
                            line(ui, &mut |ui| {
                                ui.label(RichText::new("•").size(13.0).color(soft));
                                ui.add(egui::Label::new(RichText::new(*it).size(13.0)).wrap().halign(side));
                            });
                        }
                    }
                    ui.add_space(8.0);
                    line(ui, &mut |ui| {
                            ui.label(RichText::new(t.keys).font(FontId::new(15.0, FontFamily::Name("bold".into()))).color(accent));
                        });
                    ui.add_space(2.0);
                    // Two columns: the left fits the longest shortcut but at most half; overflowing text wraps
                    let mono = FontId::new(12.0, FontFamily::Monospace);
                    let longest = keys.iter().map(|(k, _)| ui.painter().layout_no_wrap(k.to_string(), mono.clone(), ink).size().x).fold(0.0, f32::max);
                    let first = (longest + 2.0).min(ui.available_width() * 0.48);
                    for (k, w) in keys {
                        line(ui, &mut |ui| {
                            ui.allocate_ui_with_layout(Vec2::new(first, 0.0), egui::Layout::top_down(side), |ui| {
                                ui.set_width(first);
                                ui.add(egui::Label::new(RichText::new(*k).monospace().size(12.0).color(Color32::from_rgb(20, 70, 150))).wrap().halign(side));
                            });
                            ui.add_space(10.0);
                            ui.add(egui::Label::new(RichText::new(*w).size(12.5)).wrap().halign(side));
                        });
                    }
                    ui.add_space(10.0);
                    line(ui, &mut |ui| {
                            ui.label(RichText::new(t.data).font(FontId::new(15.0, FontFamily::Name("bold".into()))).color(accent));
                        });
                    ui.add_space(2.0);
                    let lines: [String; 2] = [format!("{}: {data_path}", t.saved_at), t.backup.into()];
                    for l in lines {
                        ui.add(egui::Label::new(RichText::new(l).size(12.0).color(soft)).wrap().halign(side));
                    }
                });
                // ---- Bottom
                ui.add_space(6.0);
                let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), egui::Sense::hover());
                ui.put(egui::Rect::from_min_size(row.min, Vec2::new(row.width() * 0.6, row.height())), egui::Label::new(RichText::new(t.license).size(10.5).color(soft)).halign(egui::Align::Min));
                let bw = ui.painter().layout_no_wrap(t.close.into(), FontId::new(14.0, FontFamily::Proportional), ink).size().x + 20.0;
                if ui.put(egui::Rect::from_min_size(egui::pos2(row.right() - bw, row.top()), Vec2::new(bw, row.height())), egui::Button::new(t.close)).clicked() {
                    close = true;
                }
            });
            milk.paint_drops(&vctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("milk_drops"))));
            vctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("help_border")))
                .rect_stroke(vctx.content_rect(), 0.0, egui::Stroke::new(1.0, Color32::from_rgb(150, 162, 178)), egui::StrokeKind::Inside);
            crate::chrome::edge_resize(ui, egui::Id::new("help"), crate::chrome::TITLE_H, true);
            size_changed = crate::chrome::track_size(&vctx, sizes, "help");
            vctx.request_repaint_after(std::time::Duration::from_millis(16));
        });
        self.fast = fast;
        self.ppp = ppp_now;
        if close {
            self.open = false;
            self.tex = None;
            self.init_size = None;
        }
        size_changed
    }
}

// ---------------------------------------------------------------------------------------------
// Soy milk: about every 1.2 s a drop forms at one of three spots on the lip (mostly the front), falls and slowly fills the bottom
// (same numbers as SoyMilk in the matdol app)
const MILK: Color32 = Color32::from_rgb(0xf6, 0xef, 0xdc);
const MILK_DEEP: Color32 = Color32::from_rgb(0xe2, 0xd2, 0xae);
const MEAN_INTERVAL: f32 = 1.2;
const FORM_TIME: f32 = 0.75;
const GRAVITY: f32 = 900.0;
const FILL_TIME: f32 = 90.0 * 60.0;
/// Lip spots where the soy milk drips, in the 128px millstone image
const MILL_TIPS: [(f32, f32); 3] = [(79.0, 99.5), (39.5, 95.0), (65.0, 95.0)];

struct Drop {
    x: f32,
    y: f32,
    tip_y: f32,
    vy: f32,
    r: f32,
    age: f32,
    falling: bool,
}

struct Speck {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
}

struct Ripple {
    x: f32,
    amp: f32,
    age: f32,
}

pub struct Milk {
    drops: Vec<Drop>,
    splashes: Vec<Speck>,
    bubbles: Vec<Speck>,
    ripples: Vec<Ripple>,
    level: f32,
    /// Collecting box (screen coordinates)
    bx: egui::Rect,
    tips: Vec<egui::Pos2>,
    t: f32,
    next_drop: f32,
    seed: u64,
}

impl Milk {
    fn new() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7) | 1;
        Milk { drops: vec![], splashes: vec![], bubbles: vec![], ripples: vec![], level: 0.0, bx: egui::Rect::NOTHING, tips: vec![], t: 0.0, next_drop: 0.8, seed }
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 40) as f32 / (1u64 << 24) as f32
    }

    fn depth(&self) -> f32 {
        self.bx.height() * self.level
    }

    fn surface_y(&self, x: f32) -> f32 {
        let lx = x - self.bx.left();
        let amp = (self.depth() / 14.0).min(1.0);
        let t = self.t;
        let mut y = self.bx.bottom() - self.depth() + amp * (1.7 * (lx * 0.029 + t * 1.20).sin() + 1.0 * (lx * 0.067 - t * 0.85).sin() + 0.7 * (lx * 0.012 + t * 0.45).sin());
        for r in &self.ripples {
            let d = x - r.x;
            let w = 10.0 + 45.0 * r.age;
            y += r.amp * (-r.age * 2.0).exp() * (-d * d / (2.0 * w * w)).exp() * (d * 0.22 - r.age * 8.0).cos();
        }
        y
    }

    fn step(&mut self, dt: f32) {
        self.t += dt;
        self.next_drop -= dt;
        if self.next_drop <= 0.0 && !self.tips.is_empty() {
            self.next_drop = MEAN_INTERVAL * (0.6 + 0.8 * self.rand());
            let p = self.rand();
            let n = self.tips.len();
            let tip = self.tips[if p < 0.6 || n == 1 { 0 } else if p < 0.8 || n == 2 { 1 } else { 2 }];
            if tip.y < self.surface_y(tip.x) - 4.0 {
                if !self.drops.iter().any(|d| !d.falling) {
                    self.drops.push(Drop { x: tip.x, y: tip.y, tip_y: tip.y, vy: 0.0, r: 0.0, age: 0.0, falling: false });
                }
            } else {
                // Once the pool reaches the lip: bubbles instead of drops
                self.level = (self.level + MEAN_INTERVAL / FILL_TIME).min(1.0);
                if self.level < 1.0 {
                    let (a, b, c) = (self.rand(), self.rand(), self.rand());
                    self.bubbles.push(Speck { x: tip.x + (a - 0.5) * 6.0, y: tip.y + 4.0, vx: 0.0, vy: -(10.0 + 10.0 * c), r: 1.2 + b });
                }
            }
        }
        let mut i = self.drops.len();
        while i > 0 {
            i -= 1;
            let d = &mut self.drops[i];
            d.age += dt;
            if !d.falling {
                d.r = 3.3 * (d.age / FORM_TIME).min(1.0);
                d.y = d.tip_y + d.r * 0.9;
                if d.age >= FORM_TIME {
                    d.falling = true;
                    d.vy = 15.0;
                }
                continue;
            }
            d.vy += GRAVITY * dt;
            d.y += d.vy * dt;
            let (dx, dy, dr) = (d.x, d.y, d.r);
            let s = self.surface_y(dx);
            if dy + dr < s {
                continue;
            }
            self.drops.remove(i);
            self.level = (self.level + MEAN_INTERVAL / FILL_TIME).min(1.0);
            if self.ripples.len() >= 6 {
                self.ripples.remove(0);
            }
            self.ripples.push(Ripple { x: dx, amp: 2.6, age: 0.0 });
            let k = 2 + (self.rand() * 3.0) as usize;
            for _ in 0..k {
                let (a, b, c, e) = (self.rand(), self.rand(), self.rand(), self.rand());
                self.splashes.push(Speck { x: dx, y: s - 1.0, r: 0.9 + 0.7 * a, vx: if b < 0.5 { -1.0 } else { 1.0 } * (25.0 + 70.0 * c), vy: -(80.0 + 110.0 * e) });
            }
            if self.depth() > 16.0 && self.rand() < 0.35 {
                let (a, b, c, e) = (self.rand(), self.rand(), self.rand(), self.rand());
                self.bubbles.push(Speck { x: dx + (a - 0.5) * 10.0, y: s + 8.0 + 6.0 * b, vx: 0.0, vy: -(6.0 + 8.0 * e), r: 1.0 + c });
            }
        }
        let mut i = self.splashes.len();
        while i > 0 {
            i -= 1;
            let p = &mut self.splashes[i];
            p.vy += GRAVITY * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            let (px, py, pvy) = (p.x, p.y, p.vy);
            if pvy > 0.0 && py >= self.surface_y(px) {
                self.splashes.remove(i);
            }
        }
        let t = self.t;
        let mut i = self.bubbles.len();
        while i > 0 {
            i -= 1;
            let b = &mut self.bubbles[i];
            b.y += b.vy * dt;
            b.x += (t * 3.0 + b.vy).sin() * 4.0 * dt;
            let (bx, by) = (b.x, b.y);
            if by <= self.surface_y(bx) + 1.5 {
                self.bubbles.remove(i);
                if self.ripples.len() < 6 {
                    self.ripples.push(Ripple { x: bx, amp: 0.7, age: 0.0 });
                }
            }
        }
        for r in &mut self.ripples {
            r.age += dt;
        }
        self.ripples.retain(|r| r.age <= 2.5);
    }

    /// Collected soy milk (behind the text)
    fn paint_pool(&self, p: &egui::Painter) {
        if self.bx.width() <= 0.0 || (self.level <= 0.0 && self.bubbles.is_empty()) {
            return;
        }
        let (l, w, bottom, h) = (self.bx.left(), self.bx.width(), self.bx.bottom(), self.bx.height());
        // Shading: pale and translucent at the top where drops land, denser and opaque toward the bottom
        let top = MILK.gamma_multiply(0.22);
        let deep = MILK_DEEP.gamma_multiply(0.97);
        let _ = h;
        let pool_top = (0..=((w / 6.0) as usize)).map(|k| self.surface_y(l + (k as f32 * 6.0).min(w))).fold(bottom, f32::min);
        let depth = (bottom - pool_top).max(1.0);
        let col = |y: f32| {
            let t = ((y - pool_top) / depth).clamp(0.0, 1.0);
            // Slightly curved so it does not get dense too quickly at the top
            top.lerp_to_gamma(deep, t.powf(0.8))
        };
        let mut mesh = egui::Mesh::default();
        let mut line = vec![];
        let mut x: f32 = 0.0;
        loop {
            let xx = x.min(w);
            let sy = self.surface_y(l + xx).min(bottom + 1.0);
            line.push(egui::pos2(l + xx, sy));
            if xx >= w {
                break;
            }
            x += 6.0;
        }
        let bc = col(bottom);
        for (k, pt) in line.iter().enumerate() {
            mesh.colored_vertex(*pt, col(pt.y));
            mesh.colored_vertex(egui::pos2(pt.x, bottom + 3.0), bc);
            if k > 0 {
                let i = (k * 2) as u32;
                mesh.add_triangle(i - 2, i - 1, i);
                mesh.add_triangle(i - 1, i + 1, i);
            }
        }
        p.add(egui::Shape::mesh(mesh));
        p.add(egui::Shape::line(line, egui::Stroke::new(1.4, Color32::from_rgba_unmultiplied(255, 255, 250, 0xB0))));
        for b in &self.bubbles {
            p.circle_filled(egui::pos2(b.x, b.y), b.r, Color32::from_rgba_unmultiplied(255, 255, 250, 0x70));
            p.circle_stroke(egui::pos2(b.x, b.y), b.r, egui::Stroke::new(0.8, Color32::from_rgba_unmultiplied(0xC9, 0xB7, 0x8C, 0x90)));
        }
    }

    /// Falling drops and splashes (in front of the text)
    fn paint_drops(&self, p: &egui::Painter) {
        let pen = egui::Stroke::new(0.7, Color32::from_rgba_unmultiplied(0xB8, 0xA5, 0x7A, 0xA0));
        let gleam = Color32::from_rgba_unmultiplied(255, 255, 255, 0xD0);
        for d in &self.drops {
            if d.r <= 0.2 {
                continue;
            }
            let rx = d.r * if d.falling { 0.82 } else { 0.9 };
            let ry = if d.falling { d.r * (1.25 + (d.vy / 900.0).min(0.8)) } else { d.r };
            if !d.falling {
                // Neck connecting a forming drop to the lip
                p.rect_filled(egui::Rect::from_min_size(egui::pos2(d.x - rx * 0.35, d.tip_y - 0.5), Vec2::new(rx * 0.7, (d.y - d.tip_y).max(0.0))), 0.0, MILK);
            }
            p.add(egui::Shape::ellipse_filled(egui::pos2(d.x, d.y), Vec2::new(rx, ry), MILK));
            p.add(egui::Shape::ellipse_stroke(egui::pos2(d.x, d.y), Vec2::new(rx, ry), pen));
            p.add(egui::Shape::ellipse_filled(egui::pos2(d.x - rx * 0.35, d.y - ry * 0.35), Vec2::new(rx * 0.25, ry * 0.22), gleam));
        }
        for s in &self.splashes {
            p.circle_filled(egui::pos2(s.x, s.y), s.r, MILK);
        }
    }
}
