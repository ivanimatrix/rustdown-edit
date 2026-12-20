Unicode true
!include "MUI2.nsh"

!ifndef APP_VERSION
    !define APP_VERSION "0.1.2"
!endif
!ifndef SOURCE_EXE
    !define SOURCE_EXE "target\release\rustdown-edit.exe"
!endif
!ifndef OUTFILE
    !define OUTFILE "dist\rustdown-edit-${APP_VERSION}-windows-x86_64-setup.exe"
!endif
!ifndef ICON_ICO
    !define ICON_ICO "assets\icon.ico"
!endif

Name "rustdown-edit"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\rustdown-edit"
InstallDirRegKey HKLM "Software\rustdown-edit" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_ICON "${ICON_ICO}"
!define MUI_UNICON "${ICON_ICO}"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "English"

Section "rustdown-edit" SecMain
    SetOutPath "$INSTDIR"
    File "${SOURCE_EXE}"
    File /oname=rustdown-edit.ico "${ICON_ICO}"
    WriteUninstaller "$INSTDIR\uninstall.exe"

    CreateDirectory "$SMPROGRAMS\rustdown-edit"
    CreateShortcut "$SMPROGRAMS\rustdown-edit\rustdown-edit.lnk" "$INSTDIR\rustdown-edit.exe" "" "$INSTDIR\rustdown-edit.ico" 0
    CreateShortcut "$SMPROGRAMS\rustdown-edit\Desinstalar.lnk" "$INSTDIR\uninstall.exe" "" "$INSTDIR\rustdown-edit.ico" 0
    CreateShortcut "$DESKTOP\rustdown-edit.lnk" "$INSTDIR\rustdown-edit.exe" "" "$INSTDIR\rustdown-edit.ico" 0

    WriteRegStr HKLM "Software\rustdown-edit" "InstallDir" "$INSTDIR"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\rustdown-edit" "DisplayName" "rustdown-edit"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\rustdown-edit" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\rustdown-edit" "Publisher" "rustdown-edit"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\rustdown-edit" "DisplayIcon" "$INSTDIR\rustdown-edit.ico"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\rustdown-edit" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\rustdown-edit" "NoModify" 1
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\rustdown-edit" "NoRepair" 1
SectionEnd

Section "Uninstall"
    Delete "$INSTDIR\rustdown-edit.exe"
    Delete "$INSTDIR\rustdown-edit.ico"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"
    Delete "$SMPROGRAMS\rustdown-edit\rustdown-edit.lnk"
    Delete "$SMPROGRAMS\rustdown-edit\Desinstalar.lnk"
    RMDir "$SMPROGRAMS\rustdown-edit"
    Delete "$DESKTOP\rustdown-edit.lnk"
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\rustdown-edit"
    DeleteRegKey HKLM "Software\rustdown-edit"
SectionEnd
