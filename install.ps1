#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'spaces'),
    [string]$Token = $env:GH_TOKEN,
    [switch]$FromSource,
    [string]$Exe
)

$ErrorActionPreference = 'Stop'
$repo = 'akiciemir/spaces'
$target = Join-Path $InstallDir 'spaces.exe'

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

# A running Spaces quits cleanly so it puts the Desktop folder back before the exe is replaced.
if (Test-Path $target) {
    & $target --quit
}
Get-Process spaces -ErrorAction SilentlyContinue | Wait-Process -Timeout 10 -ErrorAction SilentlyContinue
Get-Process spaces -ErrorAction SilentlyContinue | Stop-Process -Force -PassThru | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue

if ($Exe) {
    Copy-Item $Exe $target -Force
} elseif ($FromSource) {
    $root = $PSScriptRoot
    if (-not (Test-Path (Join-Path $root 'Cargo.toml'))) {
        throw 'Cargo.toml not found next to install.ps1.'
    }
    Push-Location $root
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw 'cargo build failed.' }
    } finally {
        Pop-Location
    }
    Copy-Item (Join-Path $root 'target\release\spaces.exe') $target -Force
} else {
    $headers = @{}
    if ($Token) {
        $headers.Authorization = "Bearer $Token"
    }
    $url = "https://github.com/$repo/releases/latest/download/spaces.exe"
    Invoke-WebRequest -Uri $url -OutFile $target -UseBasicParsing -Headers $headers
}

$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if (-not (Test-Path $runKey)) { New-Item -Path $runKey | Out-Null }
Set-ItemProperty -Path $runKey -Name 'spaces' -Value ('"' + $target + '"')

$programs = [Environment]::GetFolderPath('Programs')
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut((Join-Path $programs 'Spaces.lnk'))
$link.TargetPath = $target
$link.WorkingDirectory = $InstallDir
$link.Description = 'Hyprland-style workspaces for Windows'
$link.Save()

Start-Process $target

Write-Host "Spaces installed at $target"
Write-Host 'Press Win+1, Win+2, Win+3 to switch spaces. Config: %USERPROFILE%\.config\aea\.spaces\config.json'
