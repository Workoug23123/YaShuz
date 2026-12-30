!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "1.7.0"
!endif

Name "YaShuz ${VERSION}"
OutFile "dist\YaShuz-${VERSION}-windows-x86_64-setup.exe"
InstallDir "$LOCALAPPDATA\YaShuz"
InstallDirRegKey HKCU "Software\YaShuz" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
Unicode true

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\yashuz.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Запустить YaShuz"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "English"

Section "YaShuz" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"

  File "target\x86_64-pc-windows-msvc\release\yashuz.exe"
  File "LICENSE"

  WriteRegStr HKCU "Software\YaShuz" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Ярлыки в меню Пуск и на рабочем столе
  CreateDirectory "$SMPROGRAMS\YaShuz"
  CreateShortcut "$SMPROGRAMS\YaShuz\YaShuz.lnk" "$INSTDIR\yashuz.exe"
  CreateShortcut "$SMPROGRAMS\YaShuz\Удалить YaShuz.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\YaShuz.lnk" "$INSTDIR\yashuz.exe"

  ; Регистрация в «Приложения и возможности» (Windows Settings)
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YaShuz" "DisplayName" "YaShuz"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YaShuz" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YaShuz" "Publisher" "YaShuz"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YaShuz" "DisplayIcon" "$INSTDIR\yashuz.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YaShuz" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YaShuz" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YaShuz" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\yashuz.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\YaShuz\YaShuz.lnk"
  Delete "$SMPROGRAMS\YaShuz\Удалить YaShuz.lnk"
  RMDir "$SMPROGRAMS\YaShuz"
  Delete "$DESKTOP\YaShuz.lnk"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\YaShuz"
  DeleteRegKey HKCU "Software\YaShuz"
SectionEnd
