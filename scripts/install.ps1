# Install Vienna on Windows from a release .zip.
#
# What this script does:
#   1. Installs vienna.exe to %LOCALAPPDATA%\Programs\Vienna (or -InstallDir).
#   2. Installs the bundled Python engine + vendored deps into
#      %APPDATA%\dev.live-by-unix.vienna\engine\.
# Requires python3 on PATH (engine runs with it; deps are vendored).
#
# Usage: powershell -ExecutionPolicy Bypass -File install.ps1 [-ZipPath path] [-InstallDir dir]
param(
  [string]$ZipPath = "",
  [string]$InstallDir = "$env:LOCALAPPDATA\Programs\Vienna"
)
$ErrorActionPreference = "Stop"

$Repo = "live-by-unix/vienna"
$DataDir = "$env:APPDATA\dev.live-by-unix.vienna"

if (-not $ZipPath) {
  $Tag = (Invoke-RestMethod "https://api.github.com/repos/$Repo/releases/latest").tag_name
  $Target = "x86_64-pc-windows-msvc"
  $Name = "vienna-$($Tag.TrimStart('v'))-$Target"
  $ZipPath = "$env:TEMP\$Name.zip"
  Invoke-WebRequest "https://github.com/$Repo/releases/download/$Tag/$Name.zip" -OutFile $ZipPath
  $Sums = (Invoke-WebRequest "https://github.com/$Repo/releases/download/$Tag/SHA256SUMS").Content
  $Expected = ($Sums -split "`n" | Where-Object { $_ -match [regex]::Escape("$Name.zip") } | ForEach-Object { ($_ -split "\s+")[0] })
  $Actual = (Get-FileHash $ZipPath -Algorithm SHA256).Hash.ToLower()
  if ($Expected -and $Actual -ne $Expected.ToLower()) { throw "checksum mismatch" }
}

$Work = Join-Path $env:TEMP ("vienna-install-" + [guid]::NewGuid())
Expand-Archive $ZipPath -DestinationPath $Work -Force
$Pkg = Get-ChildItem $Work -Directory | Select-Object -First 1

New-Item -ItemType Directory -Force $InstallDir | Out-Null
Copy-Item "$($Pkg.FullName)\vienna.exe" "$InstallDir\vienna.exe" -Force

$EngineDir = Join-Path $DataDir "engine"
New-Item -ItemType Directory -Force $EngineDir | Out-Null
Copy-Item "$($Pkg.FullName)\engine\vienna_engine" $EngineDir -Recurse -Force
if (Test-Path "$($Pkg.FullName)\engine\pylibs") {
  Copy-Item "$($Pkg.FullName)\engine\pylibs" $EngineDir -Recurse -Force
}

Write-Host ""
Write-Host "Done. Add $InstallDir to your PATH, then:"
Write-Host "  ollama serve"
Write-Host "  ollama pull qwen3"
Write-Host "  vienna config"
Write-Host "  vienna chat"
