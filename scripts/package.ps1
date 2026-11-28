<#
.SYNOPSIS
    Builds UniEmu in release mode with static CRT linking and packages
    both dist\UniEmu-Setup.exe and dist\UniEmu-portable.zip.
#>
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root
try {
    # Ensure Cargo & MinGW (if present) are on PATH
    if (Test-Path "$env:USERPROFILE\.cargo\bin") {
        $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
    }
    $winlibs = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Filter "dlltool.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($winlibs) {
        $env:PATH = "$($winlibs.DirectoryName);$env:PATH"
    }

    Write-Host "==> Building UniEmu (release, static CRT)..." -ForegroundColor Cyan
    $env:RUSTFLAGS = "-C target-feature=+crt-static"
    cargo build --release -p launcher
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release -p launcher failed with exit code $LASTEXITCODE"
    }

    $ExePath = Join-Path $Root "target\release\launcher.exe"
    if (-not (Test-Path $ExePath)) {
        throw "Release binary not found at $ExePath"
    }

    $DistDir = Join-Path $Root "dist"
    $PortableDir = Join-Path $DistDir "portable"
    if (Test-Path $PortableDir) { Remove-Item -Recurse -Force $PortableDir }
    New-Item -ItemType Directory -Force -Path $PortableDir | Out-Null

    Copy-Item $ExePath (Join-Path $PortableDir "UniEmu.exe")
    Copy-Item (Join-Path $Root "README.md") (Join-Path $PortableDir "README.md")

    $PortableZip = Join-Path $DistDir "UniEmu-portable.zip"
    if (Test-Path $PortableZip) { Remove-Item -Force $PortableZip }
    Write-Host "==> Creating portable archive: $PortableZip" -ForegroundColor Cyan
    Compress-Archive -Path "$PortableDir\*" -DestinationPath $PortableZip -CompressionLevel Optimal
    Remove-Item -Recurse -Force $PortableDir

    # Locate Inno Setup compiler
    $IsccCandidates = @(
        "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
        "C:\Program Files\Inno Setup 6\ISCC.exe",
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
    )
    $Iscc = $IsccCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $Iscc) {
        $cmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
        if ($cmd) { $Iscc = $cmd.Source }
    }
    if (-not $Iscc) {
        throw "Inno Setup 6 (ISCC.exe) not found. Install it with: winget install JRSoftware.InnoSetup"
    }

    Write-Host "==> Building Windows installer via Inno Setup..." -ForegroundColor Cyan
    & $Iscc (Join-Path $Root "installer\uniemu.iss")
    if ($LASTEXITCODE -ne 0) {
        throw "ISCC.exe failed with exit code $LASTEXITCODE"
    }

    $SetupExe = Join-Path $DistDir "UniEmu-Setup.exe"
    Write-Host ""
    Write-Host "Build complete!" -ForegroundColor Green
    Write-Host "  Setup installer : $SetupExe"
    Write-Host "  Portable archive: $PortableZip"
}
finally {
    Pop-Location
}
