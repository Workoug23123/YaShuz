# One-line Windows installer & updater for YaShuz (x86_64).
# Usage:
#   irm https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-windows.ps1 | iex
#   & ([scriptblock]::Create((irm https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-windows.ps1))) -Tag v1.8.8

param(
    [string]$Tag = ""
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = "Workoug23123/YaShuz"
$ApiUrl = if ($Tag) {
    "https://api.github.com/repos/$Repo/releases/tags/$Tag"
} else {
    "https://api.github.com/repos/$Repo/releases/latest"
}

Write-Host "==> Поиск релиза YaShuz на GitHub..." -ForegroundColor Yellow
$Headers = @{
    "Accept"     = "application/vnd.github+json"
    "User-Agent" = "YaShuz-Installer"
}
$Release = Invoke-RestMethod -Uri $ApiUrl -Headers $Headers
$ReleaseTag = if ($Release.tag_name) { $Release.tag_name } else { "latest" }

$Asset = $Release.assets | Where-Object { $_.name -like "*-windows-x86_64-setup.exe" } | Select-Object -First 1
if (-not $Asset) {
    throw "Не найден установщик *-windows-x86_64-setup.exe в релизе $ReleaseTag."
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("yashuz-install-" + [System.Guid]::NewGuid().ToString("N").Substring(0, 8))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null
$InstallerPath = Join-Path $TempDir $Asset.name

try {
    Write-Host "==> Скачивание YaShuz $ReleaseTag ($($Asset.name))..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri $Asset.browser_download_url -OutFile $InstallerPath -UseBasicParsing

    $Running = Get-Process -Name "yashuz" -ErrorAction SilentlyContinue
    if ($Running) {
        Write-Host "==> Закрытие запущенного YaShuz..." -ForegroundColor Yellow
        $Running | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Seconds 1
    }

    Write-Host "==> Запуск установщика..." -ForegroundColor Green
    $Proc = Start-Process -FilePath $InstallerPath -Wait -PassThru
    if ($Proc.ExitCode -ne 0) {
        Write-Warning "Установщик завершился с кодом $($Proc.ExitCode)."
    } else {
        Write-Host "==> Готово! YaShuz $ReleaseTag установлен." -ForegroundColor Green
    }
} finally {
    if (Test-Path $TempDir) {
        Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
