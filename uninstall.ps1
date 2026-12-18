#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'spaces')
)

$ErrorActionPreference = 'Stop'
$exe = Join-Path $InstallDir 'spaces.exe'
$dataDir = Join-Path $env:USERPROFILE '.config\aea\.spaces'
$spacesDir = Join-Path $env:USERPROFILE 'Spaces'

# A clean quit restores the Desktop folder itself.
if (Test-Path $exe) {
    & $exe --quit
}
Get-Process spaces -ErrorAction SilentlyContinue | Wait-Process -Timeout 10 -ErrorAction SilentlyContinue
Get-Process spaces -ErrorAction SilentlyContinue | Stop-Process -Force -PassThru | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue

# After a crash or a forced stop the Desktop may still point at a space folder: put back the
# original from state.json, never a folder inside %USERPROFILE%\Spaces.
$original = Join-Path $env:USERPROFILE 'Desktop'
$stateFile = Join-Path $dataDir 'state.json'
if (Test-Path $stateFile) {
    try {
        $saved = (Get-Content $stateFile -Raw | ConvertFrom-Json).original
        if ($saved -and -not $saved.ToLowerInvariant().StartsWith(($spacesDir + '\').ToLowerInvariant())) {
            $original = $saved
        }
    } catch {
        Write-Warning "state.json could not be read; using $original"
    }
}
Add-Type -Namespace SpacesUninstall -Name Shell -MemberDefinition @'
[DllImport("shell32.dll", CharSet = CharSet.Unicode)]
public static extern int SHSetKnownFolderPath(ref Guid rfid, uint flags, IntPtr token, string path);
[DllImport("shell32.dll", CharSet = CharSet.Unicode)]
public static extern void SHChangeNotify(int eventId, uint flags, string item1, IntPtr item2);
'@
New-Item -ItemType Directory -Force -Path $original | Out-Null
$desktopId = [Guid]'B4BFCC3A-DB2C-424C-B029-7FE99A87C641'
$hr = [SpacesUninstall.Shell]::SHSetKnownFolderPath([ref]$desktopId, 0, [IntPtr]::Zero, $original)
if ($hr -lt 0) {
    Write-Warning ('Could not restore the Desktop folder (HRESULT 0x{0:X8}). Set it back in its Properties > Location.' -f $hr)
} else {
    # SHCNE_UPDATEDIR, SHCNF_PATHW
    [SpacesUninstall.Shell]::SHChangeNotify(0x1000, 5, $original, [IntPtr]::Zero)
    Write-Host "Desktop folder: $original"
}

Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'spaces' -ErrorAction SilentlyContinue
Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'Spaces.lnk') -Force -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force $InstallDir -ErrorAction SilentlyContinue

Write-Host 'Spaces removed. These were kept; delete them yourself if you no longer need them:'
Write-Host "  $spacesDir  (per-space desktop files)"
Write-Host "  $dataDir  (config, state and log)"
