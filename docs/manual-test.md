# Manual test

Run on Windows 11 24H2 or newer with the release exe. Start from a config with three spaces: space 1 `"default"`, spaces 2 and 3 `"auto"`, a wallpaper on space 2, `desklet` on space 2 if Desklet is installed, and `{ "run": "notepad", "match": "notepad.exe" }` in space 3's `apps`.

## Switching

- [ ] `Win+1`, `Win+2`, `Win+3` switch desktops within a moment; the indicator shows "2  <name>" on the new desktop and fades out.
- [ ] Fast `Win+1`/`Win+2`/`Win+1`/`Win+2`: the indicator updates without flicker.
- [ ] Win+Tab and `Win+Ctrl+Left/Right`: the wallpaper, Desktop folder and Desklet layout follow, same as with Spaces' keys.
- [ ] `Win+4` with three spaces: the 4th taskbar app opens (the key reaches Windows).
- [ ] Create a 5th desktop in Task View and go there: nothing changes (no wallpaper, folder or Desklet change).
- [ ] `Win+Shift+2` on a window: it moves to space 2 and you follow. With `"follow": false` it moves and you stay.
- [ ] A window run as administrator: `Win+Shift+2` does nothing and the log says why.
- [ ] Space 3 the first time: Notepad starts. Leave and come back: no second Notepad. With `"launch": "always"` and Notepad closed: it starts again.
- [ ] Two monitors: all switch together; the indicator is on the active window's monitor. At 150 % scaling it has the right size.

## Desktop folder

- [ ] Space 2 shows an empty desktop (`%USERPROFILE%\Spaces\<name>\Desktop`); a file saved to Desktop there is not on space 1.
- [ ] `C:\Users\Public\Desktop` shortcuts show on every space (known limit).
- [ ] Tray > Quit on space 2: the Desktop is back to the original folder.
- [ ] Sign out on space 2 and sign in: the Desktop is the original until Spaces starts, then follows the active space.
- [ ] On space 3, `taskkill /f /im spaces.exe`. The Desktop still shows space 3's folder. Start Spaces: it stays on space 3's folder. `spaces.exe --quit`: the original folder is back. `uninstall.ps1` after a forced stop also puts it back.
- [ ] Delete or corrupt `state.json` while on space 2, then start Spaces. `state.json` keeps `%USERPROFILE%\Desktop` as `original` (never a Spaces folder); a corrupt file is kept as `state.json.bad`.
- [ ] Name spaces `Kod/Web`, `a:b`, `son. `, `CON` with `"auto"`: folders are `Kod_Web`, `a_b`, `son`, `_CON`. Two `"auto"` spaces named `a/b` and `a:b`: the config is refused and the last good one stays.
- [ ] Rename an `"auto"` space while Spaces runs: a message names the old folder, its files are untouched, the new folder is used.
- [ ] Desktop in OneDrive (Known Folder Move): Spaces says per-space folders are off; wallpaper and Desklet still switch.

## Config, tray, recovery

- [ ] Save an invalid `config.json`: an error box appears, the old config keeps working. Fix it and save: it reloads.
- [ ] `"win+1": "none"`: `Win+1` opens the first taskbar app again.
- [ ] `"win+f": "space 1"`: refused, the log says the shortcut belongs to another tool.
- [ ] Tray: the space list switches; Pause makes `Win+1` reach Windows; `Win+Alt+S` toggles pause; Open config, Open log and Reload work.
- [ ] Starting `spaces.exe` again while it runs reloads the config and does not start a second copy.
- [ ] Desklet: switching spaces changes `%APPDATA%\Desklet\active_layout`; Desklet shows that layout; Desklet windows are on every desktop.
- [ ] Idle for a minute: Task Manager shows about 0 % CPU and under 20 MB memory.

## Install

- [ ] `install.ps1 -Exe <downloaded spaces.exe>`: Spaces starts, starts again after sign-in, has a Start menu entry.
- [ ] `uninstall.ps1` on space 2: Spaces quits, the Desktop is the original folder, `%USERPROFILE%\Spaces` and `.config\aea\.spaces` are still there and their paths are printed.
