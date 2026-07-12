!include "x64.nsh"
!include "LogicLib.nsh"
!include "MUI2.nsh"
!include "WordFunc.nsh"
!insertmacro WordFind
!insertmacro WordReplace

; Constants
!define APP_NAME "Application Resolution Changer"
!define APP_VERSION "1.0.0"
!define APP_PUBLISHER "Drew Chase"
!define REG_KEY "Software\${APP_NAME}"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "target\release\arc_setup.exe"
InstallDir "$LOCALAPPDATA\Programs\arc"
InstallDirRegKey HKCU "${REG_KEY}" "InstallPath"
RequestExecutionLevel user

; VI Version Keys
VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 ${APP_PUBLISHER}"
VIAddVersionKey "FileDescription" "${APP_NAME} Installer"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; MUI_LANGUAGE must come after all page declarations
!insertmacro MUI_LANGUAGE "English"

Section "Core Application" SecCore
    SetOutPath "$INSTDIR"
    File "target\release\arc.exe"
    File "LICENSE"
    File "/oname=vcruntime140.dll" "C:\Windows\SysNative\vcruntime140.dll"

    WriteUninstaller "$INSTDIR\uninstall.exe"
    WriteRegStr HKCU "${REG_KEY}" "InstallPath" "$INSTDIR"

    ; Append $INSTDIR to the user PATH if not already present.
    ; IMPORTANT: PATH must be written back as REG_EXPAND_SZ (WriteRegExpandStr),
    ; not REG_SZ. Rewriting it as REG_SZ stops Windows from expanding existing
    ; %VAR% entries (e.g. %USERPROFILE%\...), which silently breaks them.
    ; WordFind with "E+1" sets the error flag when $INSTDIR is not found.
    ReadRegStr $0 HKCU "Environment" "PATH"
    ${If} $0 == ""
        ; No existing user PATH — create it with just our directory.
        WriteRegExpandStr HKCU "Environment" "PATH" "$INSTDIR"
    ${Else}
        ClearErrors
        ${WordFind} "$0" "$INSTDIR" "E+1" $1
        ${If} ${Errors}
            ; Not present yet — append, preserving everything already there.
            WriteRegExpandStr HKCU "Environment" "PATH" "$0;$INSTDIR"
        ${EndIf}
    ${EndIf}
    ; Notify running processes (Explorer, shells) of the environment change
    SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000

    ; Add uninstall entry to Programs and Features
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" \
        "DisplayName" "${APP_NAME}"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" \
        "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" \
        "Publisher" "${APP_PUBLISHER}"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" \
        "UninstallString" "$INSTDIR\uninstall.exe"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" \
        "InstallLocation" "$INSTDIR"
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" \
        "NoModify" 1
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" \
        "NoRepair" 1
SectionEnd

Section "Uninstall"
    nsExec::Exec 'taskkill /F /IM arc.exe'

    Delete "$INSTDIR\arc.exe"
    Delete "$INSTDIR\vcruntime140.dll"
    Delete "$INSTDIR\LICENSE"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"

    ; Remove $INSTDIR from the user PATH (handles leading, trailing, and middle
    ; positions). Written back as REG_EXPAND_SZ to preserve %VAR% expansion.
    ReadRegStr $0 HKCU "Environment" "PATH"
    ${WordReplace} "$0" ";$INSTDIR" "" "+" $1
    ${WordReplace} "$1" "$INSTDIR;" "" "+" $2
    ${WordReplace} "$2" "$INSTDIR"  "" "+" $3
    WriteRegExpandStr HKCU "Environment" "PATH" "$3"
    SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000

    DeleteRegKey HKCU "${REG_KEY}"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
SectionEnd
