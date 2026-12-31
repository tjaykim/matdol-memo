; matdol memo - Windows installer (NSIS). Installs for the current user only, no administrator rights.
; Build: makensis -DVERSION=x.y.z -DSRCDIR=<folder with the exe> -DOUTFILE=<installer> matdol-memo.nsi (see build-installers.sh)
Unicode true
SetCompressor /SOLID lzma
RequestExecutionLevel user
ManifestDPIAware true

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef SRCDIR
  !define SRCDIR "."
!endif
!ifndef OUTFILE
  !define OUTFILE "matdol-memo-${VERSION}-setup.exe"
!endif

!define APPNAME "matdol memo"
!define EXE "matdol-memo.exe"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\matdol-memo"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${APPNAME}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\matdol memo"
InstallDirRegKey HKCU "${UNINST_KEY}" "InstallLocation"
BrandingText "${APPNAME} ${VERSION}"

!include "MUI2.nsh"
!include "LogicLib.nsh"

!define MUI_ICON "..\..\assets\icon.ico"
!define MUI_UNICON "..\..\assets\icon.ico"
!define MUI_ABORTWARNING
!define MUI_LANGDLL_ALLLANGUAGES
!define MUI_LANGDLL_REGISTRY_ROOT HKCU
!define MUI_LANGDLL_REGISTRY_KEY "Software\matdol-memo"
!define MUI_LANGDLL_REGISTRY_VALUENAME "InstallerLanguage"

!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
; The 'show readme' box is used as the 'start at login' checkbox (a common NSIS technique)
!define MUI_FINISHPAGE_SHOWREADME ""
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(AutoStartText)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION SetAutoStart

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; The first one is the fallback
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Korean"
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "TradChinese"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "Vietnamese"
!insertmacro MUI_LANGUAGE "Thai"
!insertmacro MUI_LANGUAGE "Indonesian"
!insertmacro MUI_LANGUAGE "Hindi"
!insertmacro MUI_LANGUAGE "Arabic"
!insertmacro MUI_RESERVEFILE_LANGDLL

LangString AutoStartText ${LANG_KOREAN} "로그인할 때 자동 실행"
LangString AutoStartText ${LANG_ENGLISH} "Start at sign-in"
LangString AutoStartText ${LANG_JAPANESE} "ログイン時に自動起動"
LangString AutoStartText ${LANG_SIMPCHINESE} "登录时自动启动"
LangString AutoStartText ${LANG_SPANISH} "Iniciar al iniciar sesión"
LangString AutoStartText ${LANG_TRADCHINESE} "登入時自動啟動"
LangString AutoStartText ${LANG_FRENCH} "Lancer à l’ouverture de session"
LangString AutoStartText ${LANG_GERMAN} "Beim Anmelden starten"
LangString AutoStartText ${LANG_ITALIAN} "Avvia all’accesso"
LangString AutoStartText ${LANG_PORTUGUESEBR} "Iniciar com o login"
LangString AutoStartText ${LANG_RUSSIAN} "Запускать при входе в систему"
LangString AutoStartText ${LANG_TURKISH} "Oturum açınca başlat"
LangString AutoStartText ${LANG_VIETNAMESE} "Chạy khi đăng nhập"
LangString AutoStartText ${LANG_THAI} "เริ่มเมื่อเข้าสู่ระบบ"
LangString AutoStartText ${LANG_INDONESIAN} "Mulai saat masuk"
LangString AutoStartText ${LANG_HINDI} "लॉग इन पर शुरू करें"
LangString AutoStartText ${LANG_ARABIC} "البدء عند تسجيل الدخول"

LangString Running ${LANG_KOREAN} "matdol memo 가 실행 중입니다. 트레이 메뉴의 '종료'로 끈 뒤 '다시 시도'를 누르세요."
LangString Running ${LANG_ENGLISH} "matdol memo is running. Quit it from the tray menu, then press Retry."
LangString Running ${LANG_JAPANESE} "matdol memo が実行中です。トレイメニューの「終了」で閉じてから「再試行」を押してください。"
LangString Running ${LANG_SIMPCHINESE} "matdol memo 正在运行。请用托盘菜单中的“退出”关闭它,然后点“重试”。"
LangString Running ${LANG_SPANISH} "matdol memo se está ejecutando. Ciérralo con ‘Salir’ en el menú de la bandeja y pulsa Reintentar."
LangString Running ${LANG_TRADCHINESE} "matdol memo 正在執行。請用系統匣選單中的「結束」關閉它,然後按「重試」。"
LangString Running ${LANG_FRENCH} "matdol memo est en cours d’exécution. Quittez-le depuis le menu de notification, puis appuyez sur Réessayer."
LangString Running ${LANG_GERMAN} "matdol memo läuft gerade. Bitte über das Menü im Infobereich beenden und dann auf Wiederholen klicken."
LangString Running ${LANG_ITALIAN} "matdol memo è in esecuzione. Esci dal menu dell’area di notifica, poi premi Riprova."
LangString Running ${LANG_PORTUGUESEBR} "O matdol memo está em execução. Saia pelo menu da bandeja e pressione Repetir."
LangString Running ${LANG_RUSSIAN} "matdol memo запущен. Закройте его через меню значка в области уведомлений и нажмите «Повтор»."
LangString Running ${LANG_TURKISH} "matdol memo çalışıyor. Tepsi menüsünden çıkın, sonra Yeniden Dene’ye basın."
LangString Running ${LANG_VIETNAMESE} "matdol memo đang chạy. Hãy thoát bằng menu khay hệ thống rồi nhấn Thử lại."
LangString Running ${LANG_THAI} "matdol memo กำลังทำงานอยู่ โปรดออกจากเมนูถาดระบบ แล้วกดลองใหม่"
LangString Running ${LANG_INDONESIAN} "matdol memo sedang berjalan. Keluar lewat menu baki, lalu tekan Coba lagi."
LangString Running ${LANG_HINDI} "matdol memo चल रहा है। ट्रे मेनू से बाहर निकलें, फिर दोबारा कोशिश दबाएँ।"
LangString Running ${LANG_ARABIC} "البرنامج matdol memo قيد التشغيل. أغلقه من قائمة علبة النظام ثم اضغط إعادة المحاولة."

LangString DelData ${LANG_KOREAN} "메모 데이터(%APPDATA%\matdol-memo)도 지울까요?$\n'아니요'를 누르면 메모는 그대로 남습니다."
LangString DelData ${LANG_ENGLISH} "Also delete your memo data (%APPDATA%\matdol-memo)?$\nChoose No to keep your memos."
LangString DelData ${LANG_JAPANESE} "メモのデータ (%APPDATA%\matdol-memo) も削除しますか?$\n「いいえ」を押すとメモは残ります。"
LangString DelData ${LANG_SIMPCHINESE} "也要删除便签数据 (%APPDATA%\matdol-memo) 吗?$\n选“否”则保留便签。"
LangString DelData ${LANG_SPANISH} "¿Borrar también los datos de las notas (%APPDATA%\matdol-memo)?$\nElige No para conservarlas."
LangString DelData ${LANG_TRADCHINESE} "也要刪除便條資料嗎?$\n(%APPDATA%\matdol-memo)$\n選「否」則保留便條。"
LangString DelData ${LANG_FRENCH} "Supprimer aussi les données de vos notes ?$\n(%APPDATA%\matdol-memo)$\nChoisissez Non pour garder vos notes."
LangString DelData ${LANG_GERMAN} "Auch Ihre Notizdaten löschen?$\n(%APPDATA%\matdol-memo)$\nMit Nein bleiben die Notizen erhalten."
LangString DelData ${LANG_ITALIAN} "Eliminare anche i dati delle note?$\n(%APPDATA%\matdol-memo)$\nScegli No per conservare le note."
LangString DelData ${LANG_PORTUGUESEBR} "Excluir também os dados das suas notas?$\n(%APPDATA%\matdol-memo)$\nEscolha Não para manter suas notas."
LangString DelData ${LANG_RUSSIAN} "Удалить также данные заметок?$\n(%APPDATA%\matdol-memo)$\nВыберите «Нет», чтобы сохранить заметки."
LangString DelData ${LANG_TURKISH} "Not verileriniz de silinsin mi?$\n(%APPDATA%\matdol-memo)$\nNotlarınızı saklamak için Hayır’ı seçin."
LangString DelData ${LANG_VIETNAMESE} "Xóa luôn dữ liệu ghi chú?$\n(%APPDATA%\matdol-memo)$\nChọn Không để giữ lại ghi chú."
LangString DelData ${LANG_THAI} "ลบข้อมูลบันทึกของคุณด้วยหรือไม่?$\n(%APPDATA%\matdol-memo)$\nเลือก ไม่ เพื่อเก็บบันทึกไว้"
LangString DelData ${LANG_INDONESIAN} "Hapus juga data memo Anda?$\n(%APPDATA%\matdol-memo)$\nPilih Tidak untuk menyimpan memo."
LangString DelData ${LANG_HINDI} "आपके नोट का डेटा भी मिटाएँ?$\n(%APPDATA%\matdol-memo)$\nनोट रखने के लिए नहीं चुनें।"
LangString DelData ${LANG_ARABIC} "هل تريد حذف بيانات ملاحظاتك أيضًا؟$\n(%APPDATA%\matdol-memo)$\nاختر لا للاحتفاظ بملاحظاتك."

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductName" "${APPNAME}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileDescription" "${APPNAME} installer"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "LegalCopyright" "tjaykim (MIT)"

; Ask to quit a running copy (both install and uninstall)
!macro WaitNotRunning UN
Function ${UN}WaitNotRunning
  check:
    nsExec::ExecToStack 'cmd /c tasklist /FI "IMAGENAME eq ${EXE}" /NH | find /I "${EXE}"'
    Pop $0
    Pop $1
    ${If} $0 == 0
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(Running)" /SD IDCANCEL IDRETRY check
      Abort
    ${EndIf}
FunctionEnd
!macroend
!insertmacro WaitNotRunning ""
!insertmacro WaitNotRunning "un."

; The language dialog is not shown if it was installed before; then keep the language chosen in the app
Var HadLang
Function .onInit
  ReadRegStr $HadLang HKCU "${MUI_LANGDLL_REGISTRY_KEY}" "${MUI_LANGDLL_REGISTRY_VALUENAME}"
  ; New users: English is preselected, whatever the Windows language is.
  ; If notes already exist (reinstall), the Windows language stays preselected
  ${If} $HadLang == ""
  ${AndIfNot} ${FileExists} "$APPDATA\matdol-memo\*.*"
    StrCpy $LANGUAGE ${LANG_ENGLISH}
  ${EndIf}
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd

Function un.onInit
  !insertmacro MUI_UNGETLANGUAGE
FunctionEnd

Function SetAutoStart
  WriteRegStr HKCU "${RUN_KEY}" "${APPNAME}" '"$INSTDIR\${EXE}"'
FunctionEnd

Section "matdol memo" SecMain
  Call WaitNotRunning
  SetOutPath "$INSTDIR"
  File "${SRCDIR}\${EXE}"
  File "${SRCDIR}\README.md"
  File "${SRCDIR}\LICENSE"
  File "${SRCDIR}\NOTICE.md"
  File "${SRCDIR}\THIRD-PARTY-LICENSES.txt"
  ${If} $HadLang == ""
  ; Tell the app the chosen language (read once at first start, then deleted)
  ${If} $LANGUAGE == ${LANG_KOREAN}
    StrCpy $0 "ko"
  ${ElseIf} $LANGUAGE == ${LANG_JAPANESE}
    StrCpy $0 "ja"
  ${ElseIf} $LANGUAGE == ${LANG_SIMPCHINESE}
    StrCpy $0 "zh"
  ${ElseIf} $LANGUAGE == ${LANG_SPANISH}
    StrCpy $0 "es"
  ${ElseIf} $LANGUAGE == ${LANG_TRADCHINESE}
    StrCpy $0 "zh-TW"
  ${ElseIf} $LANGUAGE == ${LANG_FRENCH}
    StrCpy $0 "fr"
  ${ElseIf} $LANGUAGE == ${LANG_GERMAN}
    StrCpy $0 "de"
  ${ElseIf} $LANGUAGE == ${LANG_ITALIAN}
    StrCpy $0 "it"
  ${ElseIf} $LANGUAGE == ${LANG_PORTUGUESEBR}
    StrCpy $0 "pt"
  ${ElseIf} $LANGUAGE == ${LANG_RUSSIAN}
    StrCpy $0 "ru"
  ${ElseIf} $LANGUAGE == ${LANG_TURKISH}
    StrCpy $0 "tr"
  ${ElseIf} $LANGUAGE == ${LANG_VIETNAMESE}
    StrCpy $0 "vi"
  ${ElseIf} $LANGUAGE == ${LANG_THAI}
    StrCpy $0 "th"
  ${ElseIf} $LANGUAGE == ${LANG_INDONESIAN}
    StrCpy $0 "id"
  ${ElseIf} $LANGUAGE == ${LANG_HINDI}
    StrCpy $0 "hi"
  ${ElseIf} $LANGUAGE == ${LANG_ARABIC}
    StrCpy $0 "ar"
  ${Else}
    StrCpy $0 "en"
  ${EndIf}
  FileOpen $1 "$INSTDIR\install_lang.txt" w
  FileWrite $1 $0
  FileClose $1
  ${EndIf}

  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APPNAME}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0
  ; If start at login was already on, point it to the new location
  ReadRegStr $2 HKCU "${RUN_KEY}" "${APPNAME}"
  ${If} $2 != ""
    WriteRegStr HKCU "${RUN_KEY}" "${APPNAME}" '"$INSTDIR\${EXE}"'
  ${EndIf}

  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APPNAME}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "tjaykim"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINST_KEY}" "URLInfoAbout" "https://github.com/tjaykim/matdol-memo"
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "EstimatedSize" 8000
SectionEnd

Section "Uninstall"
  Call un.WaitNotRunning
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE.md"
  Delete "$INSTDIR\THIRD-PARTY-LICENSES.txt"
  Delete "$INSTDIR\install_lang.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APPNAME}.lnk"
  DeleteRegValue HKCU "${RUN_KEY}" "${APPNAME}"
  DeleteRegKey HKCU "${UNINST_KEY}"
  DeleteRegKey HKCU "Software\matdol-memo"
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "$(DelData)" /SD IDNO IDNO keep
    RMDir /r "$APPDATA\matdol-memo"
  keep:
SectionEnd
