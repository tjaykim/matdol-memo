#!/bin/sh
# matdol memo - Linux installer (installs for the current user only, no administrator rights)
# Usage: sh matdol-memo-VERSION-linux-install.sh [--lang ko|en|ja|zh|zh-TW|es|fr|de|it|pt|ru|tr|vi|th|id|hi|ar] [--autostart yes|no] [--uninstall]
# Installs to: ~/.local/lib/matdol-memo (program), ~/.local/bin/matdol-memo (link),
#              ~/.local/share/applications/matdol-memo.desktop (menu), ~/.config/autostart (if start at login is chosen)
set -e
VERSION="@VERSION@"
LIB="$HOME/.local/lib/matdol-memo"
BIN="$HOME/.local/bin"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICONS="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps"
AUTOSTART="${XDG_CONFIG_HOME:-$HOME/.config}/autostart"

LANG_CHOICE=""
AUTO_CHOICE=""
UNINSTALL=0
while [ $# -gt 0 ]; do
  case "$1" in
    --lang) LANG_CHOICE="$2"; shift 2 ;;
    --autostart) AUTO_CHOICE="$2"; shift 2 ;;
    --uninstall) UNINSTALL=1; shift ;;
    *) shift ;;
  esac
done

if [ "$(id -u)" = "0" ]; then
  echo "Please run as your normal user, not root. / 관리자(root)가 아닌 보통 사용자로 실행하세요."
  exit 1
fi

gui() { [ -n "$DISPLAY$WAYLAND_DISPLAY" ] && command -v zenity >/dev/null 2>&1 && [ ! -t 0 ]; }

if [ "$UNINSTALL" = "1" ]; then
  exec sh "$LIB/uninstall.sh"
fi

# Installed before and notes exist: keep the language chosen in the app (unless --lang is given)
KEEP_LANG=0
if [ -z "$LANG_CHOICE" ]; then
  DATA="${XDG_DATA_HOME:-$HOME/.local/share}/matdol-memo"
  if [ -s "$DATA/location.txt" ]; then DATA=$(cat "$DATA/location.txt"); fi
  if [ -f "$DATA/data.json" ]; then
    KEEP_LANG=1
    LANG_CHOICE=$(grep -o '"lang": *"[A-Za-z-]*"' "$DATA/data.json" | head -n 1 | cut -d'"' -f4)
    # Files from before the language setting are Korean
    LANG_CHOICE=${LANG_CHOICE:-ko}
  fi
fi

# Messages in the chosen language, otherwise English
case "$LANG_CHOICE" in
  ko*) M_RUN="matdol memo 가 실행 중입니다. 트레이 메뉴의 '종료'로 끄세요."; M_ENTER="끈 뒤 Enter 를 누르세요 (그만두기 Ctrl+C): " ;;
  ja*) M_RUN="matdol memo が実行中です。トレイメニューの「終了」で閉じてください。"; M_ENTER="閉じたら Enter を押してください (中止は Ctrl+C): " ;;
  zh-TW*|zh_TW*|zh_HK*|zh_MO*|zh_Hant*) M_RUN="matdol memo 正在執行。請用系統匣選單中的「結束」關閉它。"; M_ENTER="然後按 Enter (按 Ctrl+C 停止): " ;;
  fr*) M_RUN="matdol memo est en cours d’exécution. Quittez-le depuis le menu de notification."; M_ENTER="Puis appuyez sur Entrée (Ctrl+C pour arrêter) : " ;;
  de*) M_RUN="matdol memo läuft gerade. Bitte über das Menü im Infobereich beenden."; M_ENTER="Danach Enter drücken (Strg+C bricht ab): " ;;
  it*) M_RUN="matdol memo è in esecuzione. Esci dal menu dell’area di notifica."; M_ENTER="Poi premi Invio (Ctrl+C per interrompere): " ;;
  pt*) M_RUN="O matdol memo está em execução. Saia pelo menu da bandeja."; M_ENTER="Depois pressione Enter (Ctrl+C para parar): " ;;
  ru*) M_RUN="matdol memo запущен. Закройте его через меню значка в области уведомлений."; M_ENTER="Затем нажмите Enter (Ctrl+C — прервать): " ;;
  tr*) M_RUN="matdol memo çalışıyor. Tepsi menüsünden çıkın."; M_ENTER="Sonra Enter’a basın (durdurmak için Ctrl+C): " ;;
  vi*) M_RUN="matdol memo đang chạy. Hãy thoát từ menu khay hệ thống."; M_ENTER="Thoát xong hãy nhấn Enter (Ctrl+C để dừng): " ;;
  th*) M_RUN="matdol memo กำลังทำงานอยู่ โปรดออกจากเมนูถาดระบบ"; M_ENTER="แล้วกด Enter (Ctrl+C เพื่อหยุด): " ;;
  id*) M_RUN="matdol memo sedang berjalan. Keluar lewat menu baki."; M_ENTER="Setelah keluar tekan Enter (Ctrl+C untuk berhenti): " ;;
  hi*) M_RUN="matdol memo चल रहा है। ट्रे मेनू से बाहर निकलें।"; M_ENTER="फिर Enter दबाएँ (रोकने के लिए Ctrl+C): " ;;
  ar*) M_RUN="البرنامج matdol memo قيد التشغيل. أغلقه من قائمة علبة النظام."; M_ENTER="ثم اضغط Enter (أو Ctrl+C للإيقاف): " ;;
  zh*) M_RUN="matdol memo 正在运行。请用托盘菜单中的“退出”关闭它。"; M_ENTER="关闭后按 Enter (按 Ctrl+C 停止): " ;;
  es*) M_RUN="matdol memo se está ejecutando. Ciérralo con ‘Salir’ en el menú de la bandeja."; M_ENTER="Después pulsa Enter (Ctrl+C para cancelar): " ;;
  *) M_RUN="matdol memo is running. Quit it from the tray menu."; M_ENTER="Then press Enter (Ctrl+C to stop): " ;;
esac

# Ask to quit a running copy first
while pgrep -x matdol-memo >/dev/null 2>&1; do
  if gui; then
    zenity --question --title="matdol memo" --text="$M_RUN" || exit 1
  else
    printf "%s\n%s" "$M_RUN" "$M_ENTER"
    read _ || exit 1
  fi
done

# Choose the language (English is preselected)
if [ -z "$LANG_CHOICE" ]; then
  DEF=en
  if gui; then
    LANG_CHOICE=$(zenity --list --radiolist --title="matdol memo $VERSION" --text="Language / 언어" --column="" --column="code" --column="Language" \
      $( [ $DEF = en ] && echo TRUE || echo FALSE ) en "English" \
      $( [ $DEF = ko ] && echo TRUE || echo FALSE ) ko "한국어" \
      $( [ $DEF = ja ] && echo TRUE || echo FALSE ) ja "日本語" \
      $( [ $DEF = zh ] && echo TRUE || echo FALSE ) zh "简体中文" \
      $( [ $DEF = zh-TW ] && echo TRUE || echo FALSE ) zh-TW "繁體中文" \
      $( [ $DEF = es ] && echo TRUE || echo FALSE ) es "Español" \
      $( [ $DEF = fr ] && echo TRUE || echo FALSE ) fr "Français" \
      $( [ $DEF = de ] && echo TRUE || echo FALSE ) de "Deutsch" \
      $( [ $DEF = it ] && echo TRUE || echo FALSE ) it "Italiano" \
      $( [ $DEF = pt ] && echo TRUE || echo FALSE ) pt "Português" \
      $( [ $DEF = ru ] && echo TRUE || echo FALSE ) ru "Русский" \
      $( [ $DEF = tr ] && echo TRUE || echo FALSE ) tr "Türkçe" \
      $( [ $DEF = vi ] && echo TRUE || echo FALSE ) vi "Tiếng Việt" \
      $( [ $DEF = th ] && echo TRUE || echo FALSE ) th "ไทย" \
      $( [ $DEF = id ] && echo TRUE || echo FALSE ) id "Bahasa Indonesia" \
      $( [ $DEF = hi ] && echo TRUE || echo FALSE ) hi "हिन्दी" \
      $( [ $DEF = ar ] && echo TRUE || echo FALSE ) ar "العربية" \
      --print-column=2 --height=560) || exit 1
  else
    echo "matdol memo $VERSION"
    echo "Language / 언어   [default: $DEF]"
    echo "  1) English  2) 한국어  3) 日本語  4) 简体中文"
    echo "  5) 繁體中文  6) Español  7) Français  8) Deutsch"
    echo "  9) Italiano  10) Português  11) Русский  12) Türkçe"
    echo "  13) Tiếng Việt  14) ไทย  15) Bahasa Indonesia  16) हिन्दी"
    echo "  17) العربية"
    printf "> "
    read n || n=""
    case "$n" in
      1) LANG_CHOICE=en ;;
      2) LANG_CHOICE=ko ;;
      3) LANG_CHOICE=ja ;;
      4) LANG_CHOICE=zh ;;
      5) LANG_CHOICE=zh-TW ;;
      6) LANG_CHOICE=es ;;
      7) LANG_CHOICE=fr ;;
      8) LANG_CHOICE=de ;;
      9) LANG_CHOICE=it ;;
      10) LANG_CHOICE=pt ;;
      11) LANG_CHOICE=ru ;;
      12) LANG_CHOICE=tr ;;
      13) LANG_CHOICE=vi ;;
      14) LANG_CHOICE=th ;;
      15) LANG_CHOICE=id ;;
      16) LANG_CHOICE=hi ;;
      17) LANG_CHOICE=ar ;;
      *) LANG_CHOICE=$DEF ;;
    esac
  fi
fi
case "$LANG_CHOICE" in ko|en|ja|zh|zh-TW|es|fr|de|it|pt|ru|tr|vi|th|id|hi|ar) ;; *) LANG_CHOICE=en ;; esac

case "$LANG_CHOICE" in
  ko) M_PATH="(~/.local/bin 이 PATH 에 없습니다. 프로그램 메뉴나 $LIB/matdol-memo 로 실행하세요.)"; Q_AUTO="로그인할 때 matdol memo 를 자동으로 실행할까요?"; DONE="설치했습니다. 프로그램 메뉴의 matdol memo 또는 터미널의 matdol-memo 로 실행합니다.\n지우기: sh $LIB/uninstall.sh" ;;
  ja) M_PATH="(~/.local/bin が PATH にありません。アプリメニューか $LIB/matdol-memo で起動してください。)"; Q_AUTO="ログイン時に matdol memo を自動で起動しますか?"; DONE="インストールしました。アプリメニューの matdol memo か、端末で matdol-memo と入力して起動します。\nアンインストール: sh $LIB/uninstall.sh" ;;
  zh) M_PATH="(~/.local/bin 不在 PATH 中。请从应用菜单或用 $LIB/matdol-memo 启动。)"; Q_AUTO="登录时自动启动 matdol memo 吗?"; DONE="安装完成。可从应用菜单中的 matdol memo 或在终端输入 matdol-memo 启动。\n卸载: sh $LIB/uninstall.sh" ;;
  es) M_PATH="(~/.local/bin no está en PATH; usa el menú de aplicaciones o $LIB/matdol-memo)"; Q_AUTO="¿Abrir matdol memo automáticamente al iniciar sesión?"; DONE="Instalado. Ábrelo desde el menú de aplicaciones (matdol memo) o con matdol-memo en una terminal.\nDesinstalar: sh $LIB/uninstall.sh" ;;
  zh-TW) M_PATH="(~/.local/bin 不在 PATH 中,請從應用程式選單啟動,或用 $LIB/matdol-memo)"; Q_AUTO="登入時自動啟動 matdol memo 嗎?"; DONE="安裝完成。可從應用程式選單 (matdol memo) 開啟,或在終端機輸入 matdol-memo。\n解除安裝: sh $LIB/uninstall.sh" ;;
  fr) M_PATH="(~/.local/bin n’est pas dans PATH ; utilisez le menu des applications ou $LIB/matdol-memo)"; Q_AUTO="Lancer matdol memo automatiquement à l’ouverture de session ?"; DONE="Installé. Ouvrez-le depuis le menu des applications (matdol memo) ou lancez matdol-memo dans un terminal.\nDésinstaller: sh $LIB/uninstall.sh" ;;
  de) M_PATH="(~/.local/bin ist nicht im PATH; bitte das Anwendungsmenü verwenden oder $LIB/matdol-memo)"; Q_AUTO="matdol memo beim Anmelden automatisch starten?"; DONE="Installiert. Start über das Anwendungsmenü (matdol memo) oder mit matdol-memo im Terminal.\nDeinstallieren: sh $LIB/uninstall.sh" ;;
  it) M_PATH="(~/.local/bin non è nel PATH; usa il menu delle applicazioni o $LIB/matdol-memo)"; Q_AUTO="Avviare matdol memo automaticamente all’accesso?"; DONE="Installato. Aprilo dal menu delle applicazioni (matdol memo) o esegui matdol-memo in un terminale.\nDisinstalla: sh $LIB/uninstall.sh" ;;
  pt) M_PATH="(~/.local/bin não está no PATH; use o menu de aplicativos ou $LIB/matdol-memo)"; Q_AUTO="Iniciar o matdol memo automaticamente ao entrar no sistema?"; DONE="Instalado. Abra pelo menu de aplicativos (matdol memo) ou execute matdol-memo em um terminal.\nDesinstalar: sh $LIB/uninstall.sh" ;;
  ru) M_PATH="(~/.local/bin нет в PATH; используйте меню приложений или $LIB/matdol-memo)"; Q_AUTO="Запускать matdol memo автоматически при входе в систему?"; DONE="Установлено. Откройте через меню приложений (matdol memo) или командой matdol-memo в терминале.\nУдаление: sh $LIB/uninstall.sh" ;;
  tr) M_PATH="(~/.local/bin PATH içinde değil; uygulama menüsünü kullanın ya da $LIB/matdol-memo)"; Q_AUTO="Oturum açtığınızda matdol memo otomatik başlasın mı?"; DONE="Kuruldu. Uygulama menüsünden (matdol memo) açın ya da uçbirimde matdol-memo çalıştırın.\nKaldırma: sh $LIB/uninstall.sh" ;;
  vi) M_PATH="(~/.local/bin không có trong PATH; hãy dùng menu ứng dụng hoặc $LIB/matdol-memo)"; Q_AUTO="Tự động chạy matdol memo khi bạn đăng nhập?"; DONE="Đã cài đặt. Mở từ menu ứng dụng (matdol memo) hoặc chạy matdol-memo trong terminal.\nGỡ cài đặt: sh $LIB/uninstall.sh" ;;
  th) M_PATH="(~/.local/bin ไม่อยู่ใน PATH ให้ใช้เมนูแอป หรือ $LIB/matdol-memo)"; Q_AUTO="เปิด matdol memo อัตโนมัติเมื่อเข้าสู่ระบบหรือไม่?"; DONE="ติดตั้งแล้ว เปิดจากเมนูแอป (matdol memo) หรือพิมพ์ matdol-memo ในเทอร์มินัล\nถอนการติดตั้ง: sh $LIB/uninstall.sh" ;;
  id) M_PATH="(~/.local/bin tidak ada di PATH; pakai menu aplikasi atau $LIB/matdol-memo)"; Q_AUTO="Mulai matdol memo otomatis saat Anda masuk?"; DONE="Terpasang. Buka dari menu aplikasi (matdol memo) atau jalankan matdol-memo di terminal.\nCopot pemasangan: sh $LIB/uninstall.sh" ;;
  hi) M_PATH="(~/.local/bin PATH में नहीं है; ऐप मेनू इस्तेमाल करें या $LIB/matdol-memo)"; Q_AUTO="लॉग इन करने पर matdol memo अपने-आप शुरू हो?"; DONE="इंस्टॉल हो गया। ऐप मेनू (matdol memo) से खोलें या टर्मिनल में matdol-memo चलाएँ।\nअनइंस्टॉल: sh $LIB/uninstall.sh" ;;
  ar) M_PATH="(المجلد ~/.local/bin ليس في PATH؛ استخدم قائمة التطبيقات أو $LIB/matdol-memo)"; Q_AUTO="هل تريد تشغيل matdol memo تلقائيًا عند تسجيل الدخول؟"; DONE="تم التثبيت. افتحه من قائمة التطبيقات (matdol memo) أو شغّل matdol-memo في الطرفية.\nإلغاء التثبيت: sh $LIB/uninstall.sh" ;;
  *) M_PATH="(~/.local/bin is not in PATH; use the app menu or $LIB/matdol-memo)"; Q_AUTO="Start matdol memo automatically when you sign in?"; DONE="Installed. Start it from the app menu (matdol memo) or run matdol-memo in a terminal.\nUninstall: sh $LIB/uninstall.sh" ;;
esac

if [ -z "$AUTO_CHOICE" ]; then
  if gui; then
    if zenity --question --title="matdol memo" --text="$Q_AUTO"; then AUTO_CHOICE=yes; else AUTO_CHOICE=no; fi
  else
    printf "%s [y/N] " "$Q_AUTO"
    read a || a=""
    case "$a" in y*|Y*) AUTO_CHOICE=yes ;; *) AUTO_CHOICE=no ;; esac
  fi
fi

# Unpack
mkdir -p "$LIB" "$BIN" "$APPS" "$ICONS"
LINE=$(awk '/^__PAYLOAD__$/ { print NR + 1; exit 0 }' "$0")
tail -n +"$LINE" "$0" | tar xzf - -C "$LIB"
chmod +x "$LIB/matdol-memo"
if [ "$KEEP_LANG" = 0 ]; then printf "%s" "$LANG_CHOICE" > "$LIB/install_lang.txt"; fi
cp "$LIB/icon256.png" "$ICONS/matdol-memo.png"
ln -sf "$LIB/matdol-memo" "$BIN/matdol-memo"

cat > "$APPS/matdol-memo.desktop" <<DESK
[Desktop Entry]
Type=Application
Name=matdol memo
Comment=Sticky memo boards
Exec="$LIB/matdol-memo"
Icon=matdol-memo
Terminal=false
Categories=Utility;
StartupNotify=false
DESK

if [ "$AUTO_CHOICE" = "yes" ]; then
  mkdir -p "$AUTOSTART"
  cat > "$AUTOSTART/matdol-memo.desktop" <<DESK
[Desktop Entry]
Type=Application
Name=matdol memo
Exec="$LIB/matdol-memo"
Icon=matdol-memo
X-GNOME-Autostart-enabled=true
NoDisplay=false
DESK
fi

{ echo '#!/bin/sh'; echo "L=$LANG_CHOICE"; cat <<'UNI'
# Uninstall matdol memo (asks before deleting the note data in ~/.local/share/matdol-memo)
case "$L" in
  ko) RUN="matdol memo 가 실행 중입니다. 트레이 메뉴의 '종료'로 먼저 끄세요."; ASK="메모 데이터(%s)도 지울까요? [y/N] "; GONE="메모 데이터를 지웠습니다."; KEPT="메모 데이터는 그대로 두었습니다."; END="matdol memo 를 지웠습니다." ;;
  ja) RUN="matdol memo が実行中です。先にトレイメニューの「終了」で閉じてください。"; ASK="メモのデータ (%s) も削除しますか? [y/N] "; GONE="メモのデータを削除しました。"; KEPT="メモのデータは残しました。"; END="matdol memo をアンインストールしました。" ;;
  zh) RUN="matdol memo 正在运行。请先用托盘菜单中的“退出”关闭它。"; ASK="也要删除便签数据 (%s) 吗? [y/N] "; GONE="已删除便签数据。"; KEPT="已保留便签数据。"; END="已卸载 matdol memo。" ;;
  es) RUN="matdol memo se está ejecutando. Ciérralo antes con ‘Salir’ en el menú de la bandeja."; ASK="¿Borrar también los datos de las notas (%s)? [y/N] "; GONE="Datos de las notas borrados."; KEPT="Los datos de las notas se conservan."; END="matdol memo se ha desinstalado." ;;
  zh-TW) RUN="matdol memo 正在執行。請用系統匣選單中的「結束」關閉它。"; ASK="也要刪除便條資料嗎? (%s) [y/N] "; GONE="已刪除便條資料。"; KEPT="已保留便條資料。"; END="已解除安裝 matdol memo。" ;;
  fr) RUN="matdol memo est en cours d’exécution. Quittez-le depuis le menu de notification."; ASK="Supprimer aussi les données de vos notes ? (%s) [y/N] "; GONE="Données des notes supprimées."; KEPT="Données des notes conservées."; END="matdol memo a été désinstallé." ;;
  de) RUN="matdol memo läuft gerade. Bitte über das Menü im Infobereich beenden."; ASK="Auch Ihre Notizdaten löschen? (%s) [y/N] "; GONE="Notizdaten gelöscht."; KEPT="Notizdaten bleiben erhalten."; END="matdol memo wurde deinstalliert." ;;
  it) RUN="matdol memo è in esecuzione. Esci dal menu dell’area di notifica."; ASK="Eliminare anche i dati delle note? (%s) [y/N] "; GONE="Dati delle note eliminati."; KEPT="Dati delle note conservati."; END="matdol memo è stato disinstallato." ;;
  pt) RUN="O matdol memo está em execução. Saia pelo menu da bandeja."; ASK="Excluir também os dados das suas notas? (%s) [y/N] "; GONE="Dados das notas excluídos."; KEPT="Dados das notas mantidos."; END="O matdol memo foi desinstalado." ;;
  ru) RUN="matdol memo запущен. Закройте его через меню значка в области уведомлений."; ASK="Удалить также данные заметок? (%s) [y/N] "; GONE="Данные заметок удалены."; KEPT="Данные заметок сохранены."; END="matdol memo удалён." ;;
  tr) RUN="matdol memo çalışıyor. Tepsi menüsünden çıkın."; ASK="Not verileriniz de silinsin mi? (%s) [y/N] "; GONE="Not verileri silindi."; KEPT="Not verileri saklandı."; END="matdol memo kaldırıldı." ;;
  vi) RUN="matdol memo đang chạy. Hãy thoát từ menu khay hệ thống."; ASK="Xóa luôn dữ liệu ghi chú? (%s) [y/N] "; GONE="Đã xóa dữ liệu ghi chú."; KEPT="Dữ liệu ghi chú được giữ lại."; END="Đã gỡ matdol memo." ;;
  th) RUN="matdol memo กำลังทำงานอยู่ โปรดออกจากเมนูถาดระบบ"; ASK="ลบข้อมูลบันทึกของคุณด้วยหรือไม่? (%s) [y/N] "; GONE="ลบข้อมูลบันทึกแล้ว"; KEPT="เก็บข้อมูลบันทึกไว้แล้ว"; END="ถอนการติดตั้ง matdol memo แล้ว" ;;
  id) RUN="matdol memo sedang berjalan. Keluar lewat menu baki."; ASK="Hapus juga data memo Anda? (%s) [y/N] "; GONE="Data memo dihapus."; KEPT="Data memo tetap disimpan."; END="matdol memo telah dicopot." ;;
  hi) RUN="matdol memo चल रहा है। ट्रे मेनू से बाहर निकलें।"; ASK="आपके नोट का डेटा भी मिटाएँ? (%s) [y/N] "; GONE="नोट का डेटा मिटाया गया।"; KEPT="नोट का डेटा रखा गया।"; END="matdol memo अनइंस्टॉल हुआ।" ;;
  ar) RUN="البرنامج matdol memo قيد التشغيل. أغلقه من قائمة علبة النظام."; ASK="هل تريد حذف بيانات ملاحظاتك أيضًا؟ (%s) [y/N] "; GONE="حُذفت بيانات الملاحظات."; KEPT="تم الاحتفاظ ببيانات الملاحظات."; END="أُلغي تثبيت matdol memo." ;;
  *) RUN="matdol memo is running. Quit it first (tray menu > Quit)."; ASK="Also delete your memo data (%s)? [y/N] "; GONE="Memo data deleted."; KEPT="Memo data kept."; END="matdol memo removed." ;;
esac
LIB="$HOME/.local/lib/matdol-memo"
if pgrep -x matdol-memo >/dev/null 2>&1; then
  echo "$RUN"
  exit 1
fi
rm -f "$HOME/.local/bin/matdol-memo"
rm -f "${XDG_DATA_HOME:-$HOME/.local/share}/applications/matdol-memo.desktop"
rm -f "${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps/matdol-memo.png"
rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/matdol-memo.desktop"
rm -rf "$LIB"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}/matdol-memo"
if [ -d "$DATA" ]; then
  printf "$ASK" "$DATA"
  read a || a=""
  case "$a" in y*|Y*) rm -rf "$DATA"; echo "$GONE" ;; *) echo "$KEPT" ;; esac
fi
echo "$END"
UNI
} > "$LIB/uninstall.sh"
chmod +x "$LIB/uninstall.sh"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" >/dev/null 2>&1 || true

if gui; then
  zenity --info --title="matdol memo" --text="$(printf "$DONE")" || true
else
  printf "$DONE\n"
fi
case ":$PATH:" in *":$BIN:"*) ;; *) echo "$M_PATH";; esac

# Tell which system libraries are missing (they are part of most desktops, so nothing is installed here)
has() { { ldconfig -p 2>/dev/null || /sbin/ldconfig -p 2>/dev/null; } | grep -q "$1"; }
if has libc.so.6; then
  has libgtk-3.so.0 || echo "Missing library: GTK 3 (Debian/Ubuntu: libgtk-3-0). matdol memo needs it to start."
  has libxkbcommon-x11.so.0 || echo "Missing library: libxkbcommon-x11 (Debian/Ubuntu: libxkbcommon-x11-0). It is needed to start on X11."
  has 'lib\(ayatana-\)\{0,1\}appindicator3.so.1' || echo "No tray icon library found (Debian/Ubuntu: libayatana-appindicator3-1). matdol memo works without it, but shows no tray icon."
fi
exit 0
__PAYLOAD__
