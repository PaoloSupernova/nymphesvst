; Windows setup for the launcher. Build: makensis -DEXE=path -DVERSION=x.y.z -DOUT=path setup.nsi
; The launcher runs this silently to update itself.
Unicode true
!include MUI2.nsh
!include x64.nsh
!define NAME "Supernova Synths"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAME}"

Name "${NAME}"
OutFile "${OUT}"
InstallDir "$PROGRAMFILES64\${NAME}"
; The launcher asks for administrator rights when it installs plugins, so its own folder must be one
; that other programs cannot write to.
RequestExecutionLevel admin
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "${NAME}"
VIAddVersionKey FileDescription "${NAME} setup"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey LegalCopyright "GPL-3.0-or-later"

!define MUI_ICON "..\apps\launcher\assets\icon.ico"
!define MUI_UNICON "..\apps\launcher\assets\icon.ico"
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "Open ${NAME}"
!define MUI_FINISHPAGE_RUN_FUNCTION Open
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; Through Explorer, so the launcher runs as the user and not as administrator
Function Open
  Exec '"$WINDIR\explorer.exe" "$INSTDIR\${NAME}.exe"'
FunctionEnd

Section
  SetShellVarContext all
  SetRegView 64
  SetOutPath "$INSTDIR"
  ; an updating launcher needs a moment to close
  StrCpy $0 0
  retry:
    ClearErrors
    Delete "$INSTDIR\${NAME}.exe"
    IfErrors 0 free
    IntOp $0 $0 + 1
    IntCmp $0 40 stuck
    Sleep 250
    Goto retry
  stuck:
    MessageBox MB_OK|MB_ICONEXCLAMATION "Close ${NAME}, then run this setup again." /SD IDOK
    SetErrorLevel 2
    Abort
  free:
  File "/oname=${NAME}.exe" "${EXE}"
  File /oname=LICENSE.txt "..\LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\${NAME}.exe"
  WriteRegStr HKLM "${UNINSTALL}" DisplayName "${NAME}"
  WriteRegStr HKLM "${UNINSTALL}" DisplayVersion "${VERSION}"
  WriteRegStr HKLM "${UNINSTALL}" DisplayIcon "$INSTDIR\${NAME}.exe"
  WriteRegStr HKLM "${UNINSTALL}" UninstallString '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKLM "${UNINSTALL}" NoModify 1
  WriteRegDWORD HKLM "${UNINSTALL}" NoRepair 1
  IfSilent 0 +2
    Call Open
SectionEnd

; Leaves the synths alone: projects may still need them
Section Uninstall
  SetShellVarContext all
  SetRegView 64
  Delete "$INSTDIR\${NAME}.exe"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NAME}.lnk"
  DeleteRegKey HKLM "${UNINSTALL}"
SectionEnd
