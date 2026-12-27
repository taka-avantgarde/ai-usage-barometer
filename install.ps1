# AI Usage Barometer — Windows Installer (PowerShell 5.1+ / 7+)
#
#   irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install.ps1 | iex
#
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Owner = 'taka-avantgarde'
$Repo  = 'ai-usage-barometer'
$ApiUrl = "https://api.github.com/repos/$Owner/$Repo/releases/latest"
$AllowedPrefix = "https://github.com/$Owner/$Repo/releases/download/"

Write-Host 'Checking latest AI Usage Barometer release...'
$Release = Invoke-RestMethod -Uri $ApiUrl -Headers @{
    'Accept'     = 'application/vnd.github+json'
    'User-Agent' = 'AIUsageBarometer-Installer'
} -TimeoutSec 15

$Tag = [string]$Release.tag_name
if ($Tag -notmatch '^v?(\d+\.\d+\.\d+)$') {
    throw "Invalid release version tag: $Tag"
}
$Version = $Matches[1]
$SetupName = "AIUsageBarometer-Setup-v$Version.exe"
$SumsName  = "SHA256SUMS-Windows-v$Version.txt"

$SetupAsset = $Release.assets | Where-Object { $_.name -eq $SetupName } | Select-Object -First 1
$SumsAsset  = $Release.assets | Where-Object { $_.name -eq $SumsName }  | Select-Object -First 1

if (-not $SetupAsset -or -not $SetupAsset.browser_download_url.StartsWith($AllowedPrefix)) {
    throw "Windows installer asset ($SetupName) was not found in release $Tag."
}
if (-not $SumsAsset -or -not $SumsAsset.browser_download_url.StartsWith($AllowedPrefix)) {
    throw "SHA-256 manifest ($SumsName) was not found in release $Tag."
}

$TempDir = Join-Path ([IO.Path]::GetTempPath()) ("ai-usage-barometer-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $TempDir | Out-Null
try {
    $SetupPath = Join-Path $TempDir $SetupName
    $SumsPath  = Join-Path $TempDir $SumsName

    Write-Host "Downloading $SetupName..."
    Invoke-WebRequest -Uri $SetupAsset.browser_download_url -OutFile $SetupPath -UseBasicParsing -TimeoutSec 120
    Invoke-WebRequest -Uri $SumsAsset.browser_download_url  -OutFile $SumsPath  -UseBasicParsing -TimeoutSec 30

    # Fail-closed SHA-256 verification
    $ExpectedHash = $null
    foreach ($Line in (Get-Content -Path $SumsPath)) {
        if ($Line -match '^\s*([0-9a-fA-F]{64})\s+\*?(.+?)\s*$') {
            if ($Matches[2].ToLowerInvariant() -eq $SetupName.ToLowerInvariant()) {
                $ExpectedHash = $Matches[1].ToLowerInvariant()
                break
            }
        }
    }
    if (-not $ExpectedHash) {
        throw "Checksum entry for $SetupName is missing from $SumsName."
    }
    $ActualHash = (Get-FileHash -Path $SetupPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($ActualHash -ne $ExpectedHash) {
        throw "SHA-256 mismatch for $SetupName (expected $ExpectedHash, got $ActualHash)."
    }
    Write-Host 'SHA-256 verified.'

    Write-Host 'Installing AI Usage Barometer (per-user, no admin required)...'
    $Proc = Start-Process -FilePath $SetupPath -ArgumentList '/S', '/AUTORELAUNCH=1' -Wait -PassThru
    if ($Proc.ExitCode -ne 0) {
        throw "Installer exited with code $($Proc.ExitCode)."
    }
    Write-Host "Installed AI Usage Barometer v$Version successfully."
    Write-Host 'Right-click the tray icon, taskbar icon, or floating bar for settings.'
}
finally {
    Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}
