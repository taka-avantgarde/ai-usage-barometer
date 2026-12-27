# AI Usage Barometer — Windows Uninstaller (PowerShell 5.1+ / 7+)
#
#   irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.ps1 | iex
#
$ErrorActionPreference = 'SilentlyContinue'

$InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\AIUsageBarometer'
$Uninstaller = Join-Path $InstallDir 'Uninstall.exe'

if (Test-Path $Uninstaller) {
    Start-Process -FilePath $Uninstaller -ArgumentList '/S' -Wait
} else {
    $Exe = Join-Path $InstallDir 'AIUsageBarometer.exe'
    if (Test-Path $Exe) {
        Start-Process -FilePath $Exe -ArgumentList '--quit' -Wait
    }
    Stop-Process -Name 'AIUsageBarometer' -Force -ErrorAction SilentlyContinue
    Remove-Item -Path $InstallDir -Recurse -Force -ErrorAction SilentlyContinue
}

Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'AIUsageBarometer' -ErrorAction SilentlyContinue
Remove-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AIUsageBarometer' -Recurse -Force -ErrorAction SilentlyContinue

$CacheRoot = Join-Path $env:USERPROFILE '.cache'
foreach ($Sub in @('claude-codex-bar', 'codex-usage-barometer', 'gemini-usage-barometer')) {
    Remove-Item -Path (Join-Path $CacheRoot $Sub) -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host 'AI Usage Barometer removed.'
