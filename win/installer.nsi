; AI Usage Barometer — Per-user NSIS Installer (zero UAC prompt)
Unicode True
!include "FileFunc.nsh"
!include "LogicLib.nsh"

!ifndef VERSION
  !define VERSION "0.11.2"
!endif
!ifndef BIN_PATH
  !define BIN_PATH "AIUsageBarometer.exe"
!endif
!ifndef ICON_PATH
  !define ICON_PATH "app.ico"
!endif
!ifndef OUT_PATH
  !define OUT_PATH "AIUsageBarometer-Setup-v${VERSION}.exe"
!endif

Name "AI Usage Barometer ${VERSION}"
OutFile "${OUT_PATH}"
InstallDir "$LOCALAPPDATA\Programs\AIUsageBarometer"
InstallDirRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails nevershow
ShowUnInstDetails nevershow

Icon "${ICON_PATH}"
UninstallIcon "${ICON_PATH}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "AI Usage Barometer"
VIAddVersionKey "CompanyName" "Atlas Associates Inc."
VIAddVersionKey "FileDescription" "AI Usage Barometer Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 Takayuki Miyano / Atlas Associates Inc."

Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Var Params
Var AutoRelaunch

Function .onInit
  ${GetParameters} $Params
  ClearErrors
  ${GetOptions} $Params "/AUTORELAUNCH=" $AutoRelaunch
  IfErrors 0 +2
    StrCpy $AutoRelaunch "0"
FunctionEnd

Section "Install"
  ; Gracefully stop any running instance before replacing the binary.
  IfFileExists "$INSTDIR\AIUsageBarometer.exe" 0 +5
    nsExec::Exec '"$INSTDIR\AIUsageBarometer.exe" --quit'
    Sleep 400
    nsExec::Exec 'taskkill /F /IM AIUsageBarometer.exe'
    Sleep 200

  SetOutPath "$INSTDIR"
  File "/oname=AIUsageBarometer.exe" "${BIN_PATH}"
  File "/oname=app.ico" "${ICON_PATH}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateShortcut "$SMPROGRAMS\AI Usage Barometer.lnk" "$INSTDIR\AIUsageBarometer.exe" "" "$INSTDIR\app.ico" 0

  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "DisplayName" "AI Usage Barometer"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "Publisher" "Atlas Associates Inc."
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "DisplayIcon" "$INSTDIR\AIUsageBarometer.exe,0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "URLInfoAbout" "https://github.com/taka-avantgarde/ai-usage-barometer"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer" "NoRepair" 1

  ; Launch automatically after interactive install or silent auto-update with /AUTORELAUNCH=1.
  ${If} ${Silent}
    ${If} $AutoRelaunch == "1"
      Exec '"$INSTDIR\AIUsageBarometer.exe"'
    ${EndIf}
  ${Else}
    Exec '"$INSTDIR\AIUsageBarometer.exe"'
  ${EndIf}
SectionEnd

Section "Uninstall"
  IfFileExists "$INSTDIR\AIUsageBarometer.exe" 0 +5
    nsExec::Exec '"$INSTDIR\AIUsageBarometer.exe" --quit'
    Sleep 400
    nsExec::Exec 'taskkill /F /IM AIUsageBarometer.exe'
    Sleep 200

  Delete "$SMPROGRAMS\AI Usage Barometer.lnk"
  Delete "$INSTDIR\AIUsageBarometer.exe"
  Delete "$INSTDIR\app.ico"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "AIUsageBarometer"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer"
SectionEnd
