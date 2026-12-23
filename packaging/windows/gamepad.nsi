; NSIS installer for Gamepad (pattern from ../mesh). Supports x86_64 and arm64.
Unicode True

!ifndef VERSION
  !define VERSION "0.1.0"
!endif
!ifndef ARCH
  !define ARCH "x86_64"
!endif
!ifndef BIN_DIR
  !define BIN_DIR "target\release"
!endif
!ifndef ASSETS_DIR
  !define ASSETS_DIR "packaging\windows\assets"
!endif
!ifndef OUT_DIR
  !define OUT_DIR "dist"
!endif

!define APP "Gamepad"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP}"

Name "${APP}"
OutFile "${OUT_DIR}\gamepad-${VERSION}-windows-${ARCH}.exe"
InstallDir "$PROGRAMFILES64\${APP}"
InstallDirRegKey HKLM "Software\${APP}" "Install_Dir"
RequestExecutionLevel admin

!include "MUI2.nsh"
!include "FileFunc.nsh"

!define MUI_ABORTWARNING
!define MUI_ICON "${ASSETS_DIR}\gamepad.ico"
!define MUI_UNICON "${ASSETS_DIR}\gamepad.ico"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\gamepad.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Same languages as the app (spec 006).
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "Korean"
!insertmacro MUI_LANGUAGE "Dutch"
!insertmacro MUI_LANGUAGE "Polish"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "TradChinese"

LangString SEC_CORE ${LANG_ENGLISH} "Gamepad (required)"
LangString SEC_STARTMENU ${LANG_ENGLISH} "Start Menu shortcut"
LangString SEC_DESKTOP ${LANG_ENGLISH} "Desktop shortcut"
LangString SEC_CORE ${LANG_SPANISH} "Gamepad (requerido)"
LangString SEC_STARTMENU ${LANG_SPANISH} "Acceso directo en el Menú Inicio"
LangString SEC_DESKTOP ${LANG_SPANISH} "Acceso directo en el Escritorio"
LangString SEC_CORE ${LANG_PORTUGUESEBR} "Gamepad (obrigatório)"
LangString SEC_STARTMENU ${LANG_PORTUGUESEBR} "Atalho no Menu Iniciar"
LangString SEC_DESKTOP ${LANG_PORTUGUESEBR} "Atalho na Área de Trabalho"
LangString SEC_CORE ${LANG_GERMAN} "Gamepad (erforderlich)"
LangString SEC_STARTMENU ${LANG_GERMAN} "Startmenü-Verknüpfung"
LangString SEC_DESKTOP ${LANG_GERMAN} "Desktop-Verknüpfung"
LangString SEC_CORE ${LANG_FRENCH} "Gamepad (requis)"
LangString SEC_STARTMENU ${LANG_FRENCH} "Raccourci dans le menu Démarrer"
LangString SEC_DESKTOP ${LANG_FRENCH} "Raccourci sur le Bureau"
LangString SEC_CORE ${LANG_ITALIAN} "Gamepad (obbligatorio)"
LangString SEC_STARTMENU ${LANG_ITALIAN} "Collegamento nel menu Start"
LangString SEC_DESKTOP ${LANG_ITALIAN} "Collegamento sul desktop"
LangString SEC_CORE ${LANG_JAPANESE} "Gamepad (必須)"
LangString SEC_STARTMENU ${LANG_JAPANESE} "スタート メニューのショートカット"
LangString SEC_DESKTOP ${LANG_JAPANESE} "デスクトップのショートカット"
LangString SEC_CORE ${LANG_KOREAN} "Gamepad (필수)"
LangString SEC_STARTMENU ${LANG_KOREAN} "시작 메뉴 바로 가기"
LangString SEC_DESKTOP ${LANG_KOREAN} "바탕 화면 바로 가기"
LangString SEC_CORE ${LANG_DUTCH} "Gamepad (vereist)"
LangString SEC_STARTMENU ${LANG_DUTCH} "Snelkoppeling in het menu Start"
LangString SEC_DESKTOP ${LANG_DUTCH} "Snelkoppeling op het bureaublad"
LangString SEC_CORE ${LANG_POLISH} "Gamepad (wymagane)"
LangString SEC_STARTMENU ${LANG_POLISH} "Skrót w menu Start"
LangString SEC_DESKTOP ${LANG_POLISH} "Skrót na pulpicie"
LangString SEC_CORE ${LANG_RUSSIAN} "Gamepad (обязательно)"
LangString SEC_STARTMENU ${LANG_RUSSIAN} "Ярлык в меню «Пуск»"
LangString SEC_DESKTOP ${LANG_RUSSIAN} "Ярлык на рабочем столе"
LangString SEC_CORE ${LANG_TURKISH} "Gamepad (gerekli)"
LangString SEC_STARTMENU ${LANG_TURKISH} "Başlat menüsü kısayolu"
LangString SEC_DESKTOP ${LANG_TURKISH} "Masaüstü kısayolu"
LangString SEC_CORE ${LANG_SIMPCHINESE} "Gamepad（必需）"
LangString SEC_STARTMENU ${LANG_SIMPCHINESE} "开始菜单快捷方式"
LangString SEC_DESKTOP ${LANG_SIMPCHINESE} "桌面快捷方式"
LangString SEC_CORE ${LANG_TRADCHINESE} "Gamepad（必要）"
LangString SEC_STARTMENU ${LANG_TRADCHINESE} "開始功能表捷徑"
LangString SEC_DESKTOP ${LANG_TRADCHINESE} "桌面捷徑"

Section $(SEC_CORE) SecCore
  SectionIn RO
  SetShellVarContext all
  SetOutPath "$INSTDIR"
  File "${BIN_DIR}\gamepad.exe"
  File "${ASSETS_DIR}\gamepad.ico"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKLM "Software\${APP}" "Install_Dir" "$INSTDIR"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayName" "${APP}"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\gamepad.ico"
  WriteRegStr HKLM "${UNINST_KEY}" "Publisher" "odevsa"
  WriteRegStr HKLM "${UNINST_KEY}" "URLInfoAbout" "https://github.com/odevsa/gamepad"
  WriteRegStr HKLM "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKLM "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNINST_KEY}" "NoRepair" 1
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\App Paths\gamepad.exe" "" "$INSTDIR\gamepad.exe"
SectionEnd

Section $(SEC_STARTMENU) SecStartMenu
  SetShellVarContext all
  CreateDirectory "$SMPROGRAMS\${APP}"
  CreateShortcut "$SMPROGRAMS\${APP}\${APP}.lnk" "$INSTDIR\gamepad.exe" "" "$INSTDIR\gamepad.ico" 0
  CreateShortcut "$SMPROGRAMS\${APP}\Uninstall ${APP}.lnk" "$INSTDIR\uninstall.exe"
SectionEnd

Section /o $(SEC_DESKTOP) SecDesktop
  SetShellVarContext all
  CreateShortcut "$DESKTOP\${APP}.lnk" "$INSTDIR\gamepad.exe" "" "$INSTDIR\gamepad.ico" 0
SectionEnd

Section "-Post"
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKLM "${UNINST_KEY}" "EstimatedSize" "$0"
SectionEnd

Section "Uninstall"
  SetShellVarContext all
  Delete "$INSTDIR\gamepad.exe"
  Delete "$INSTDIR\gamepad.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}\${APP}.lnk"
  Delete "$SMPROGRAMS\${APP}\Uninstall ${APP}.lnk"
  RMDir "$SMPROGRAMS\${APP}"
  Delete "$DESKTOP\${APP}.lnk"
  DeleteRegKey HKLM "${UNINST_KEY}"
  DeleteRegKey HKLM "Software\${APP}"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\App Paths\gamepad.exe"
SectionEnd
