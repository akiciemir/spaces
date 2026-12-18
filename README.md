<a id="readme-top"></a>

[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/akiciemir/spaces">
    <img src="assets/logo.svg" alt="Logo" width="80" height="80">
  </a>

  <h3 align="center">Spaces</h3>

  <p align="center">
    Hyprland-style workspaces for Windows 11: <code>Win+1…9</code> switches virtual desktops, each with its own wallpaper, desktop folder, Desklet layout and apps.
    <br />
    <a href="#usage"><strong>Explore the docs »</strong></a>
    <br />
    <br />
    <a href="https://github.com/akiciemir/spaces/releases">Download</a>
    &middot;
    <a href="https://github.com/akiciemir/spaces/issues/new?labels=bug">Report Bug</a>
    &middot;
    <a href="https://github.com/akiciemir/spaces/issues/new?labels=enhancement">Request Feature</a>
    <br />
    English | <a href="README.tr.md">Türkçe</a>
  </p>
</div>

<details>
  <summary>Table of Contents</summary>
  <ol>
    <li><a href="#about-the-project">About The Project</a><ul><li><a href="#built-with">Built With</a></li></ul></li>
    <li><a href="#getting-started">Getting Started</a><ul><li><a href="#prerequisites">Prerequisites</a></li><li><a href="#installation">Installation</a></li></ul></li>
    <li><a href="#usage">Usage</a><ul><li><a href="#configuration">Configuration</a></li><li><a href="#known-limits">Known limits</a></li></ul></li>
    <li><a href="#roadmap">Roadmap</a></li>
    <li><a href="#contributing">Contributing</a></li>
    <li><a href="#license">License</a></li>
    <li><a href="#contact">Contact</a></li>
    <li><a href="#acknowledgments">Acknowledgments</a></li>
  </ol>
</details>

<a id="about-the-project"></a>

## About The Project

Windows already has virtual desktops, but switching with Win+Tab is slow and every desktop looks the same. Spaces turns them into workspaces:

- `Win+1…9` jumps to space 1 to 9. `Win+Shift+1…9` sends the active window there and follows it.
- Each space can have its own wallpaper, its own Desktop folder (so files on the desktop belong to a space), its own [Desklet](https://github.com/akiciemir/desklet) layout and a group of apps that start the first time you enter it.
- It does not matter how you switch: Spaces' keys, Win+Tab, `Win+Ctrl+Left/Right` or Task View all apply the space.
- A small indicator shows the space number and name on every switch.
- Everything is in one `config.json` that reloads while Spaces runs.

Spaces never deletes desktops, never moves or deletes your files, and puts your Desktop folder back when it quits.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="built-with"></a>

### Built With

* [![Rust][Rust-badge]][Rust-url]
* [winvd](https://github.com/Ciantic/VirtualDesktopAccessor) for the virtual desktop API

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="getting-started"></a>

## Getting Started

<a id="prerequisites"></a>

### Prerequisites

- Windows 11 24H2 (build 26100) or newer, x64. Windows 10 and older Windows 11 builds are not supported.
- Rust stable, only to build from source.

Spaces drives virtual desktops through an undocumented Windows interface. A Windows update can break it. When that happens, Spaces lets go of `Win+1…9`, restores your Desktop folder and says "Unsupported Windows build" until a new version is out.

<a id="installation"></a>

### Installation

Download the latest release, make Spaces start when you sign in, and start it:

```powershell
irm https://raw.githubusercontent.com/akiciemir/spaces/main/install.ps1 | iex
```

Or from a clone, with an exe you built or downloaded:

```powershell
.\install.ps1 -FromSource                 # builds with cargo
.\install.ps1 -Exe C:\Downloads\spaces.exe
```

The installer puts `spaces.exe` in `%LOCALAPPDATA%\spaces`, adds a Start menu shortcut, starts Spaces when you sign in and starts it now. To remove it:

```powershell
.\uninstall.ps1
```

The uninstaller quits Spaces, puts the Desktop folder back to the one you had before Spaces, and removes the exe, the shortcut and the sign-in entry. It does not touch `%USERPROFILE%\Spaces` (your per-space desktop files) or `%USERPROFILE%\.config\aea\.spaces` (config, state and log); it prints both paths so you can delete them yourself.

The exe is not signed, so SmartScreen may warn the first time it runs.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="usage"></a>

## Usage

| Keys | Action |
|---|---|
| `Win+1` … `Win+9` | Go to that space |
| `Win+Shift+1` … `Win+Shift+9` | Move the active window to that space (and follow it) |
| `Win+Alt+S` | Pause or resume Spaces' keys |

Space N is the Nth virtual desktop. On start Spaces adds missing desktops at the end and names those that still have Windows' default name ("Desktop 2") after their space. A name you gave a desktop is kept. If you have more desktops than spaces, the extra ones work as before and Spaces leaves them alone; `Win+N` with no space N goes to Windows as usual.

`Win+1…9` normally opens the Nth taskbar app. While Spaces runs, those keys switch spaces instead. To keep Windows' behavior for a key, set it to `"none"` in `keys`, or pause Spaces from the tray or with `Win+Alt+S`.

The tray menu lists the spaces (click to switch) and has Pause, Open config, Open log, Reload and Quit. `spaces.exe --quit` stops a running Spaces from the command line; starting `spaces.exe` again while it runs reloads the config.

<a id="configuration"></a>

### Configuration

The config is `%USERPROFILE%\.config\aea\.spaces\config.json`. It is created with defaults on first start and reloads when you save it. If it has an error, Spaces keeps the last good config and shows the error.

```json
{
  "language": "auto",
  "spaces": [
    { "name": "Main", "desktop": "default" },
    {
      "name": "Code",
      "wallpaper": "C:\\Users\\me\\Pictures\\code.jpg",
      "desktop": "auto",
      "desklet": "code",
      "apps": [
        { "run": "code", "match": "Code.exe" },
        { "run": "wt", "args": "-d C:\\src", "match": "WindowsTerminal.exe" }
      ]
    }
  ],
  "launch": "first",
  "follow": true,
  "osd": { "enabled": true, "duration_ms": 600, "anim_ms": 200 },
  "keys": { "win+1": "space 1", "win+shift+1": "move 1" }
}
```

| Key | Default | Meaning |
|---|---|---|
| `language` | `"auto"` | `"auto"` (Windows display language), `"en"` or `"tr"` |
| `spaces` | 3 spaces | 1 to 9 spaces, in desktop order |
| `spaces[].name` | `"1"`, `"2"`, `"3"` | Shown in the indicator, the tray and as the desktop name. Must be unique |
| `spaces[].wallpaper` | `null` | Absolute path to an image. Empty: the wallpaper is not changed for this space |
| `spaces[].desktop` | first `"default"`, others `"auto"` | Desktop folder: `"default"` is your own Desktop, `"auto"` is `%USERPROFILE%\Spaces\<name>\Desktop` (created when needed), or an absolute path |
| `spaces[].desklet` | `null` | Desklet layout name (`A-Z a-z 0-9 _ -`, up to 64). Empty: Desklet is not told anything |
| `spaces[].apps` | `[]` | Apps to start when you enter the space and none of their windows is on it |
| `spaces[].apps[].run` | | What to start, as in Win+R: an exe name, a path or a shortcut |
| `spaces[].apps[].args` | `null` | Command-line arguments |
| `spaces[].apps[].cwd` | `null` | Working folder |
| `spaces[].apps[].match` | | Exe file name of its window, such as `Code.exe` (case does not matter). Used to see if it already runs on that desktop |
| `launch` | `"first"` | `"first"`: start apps only on the first visit since Spaces started; `"always"`: on every visit |
| `follow` | `true` | After `Win+Shift+N`, go along with the window |
| `osd` | | The switch indicator |
| `osd.enabled` | `true` | Show it |
| `osd.duration_ms` | `600` | How long it stays, fades included (1 to 10000) |
| `osd.anim_ms` | `200` | Fade in and fade out time each; twice this must fit in `osd.duration_ms` |
| `osd.font` | `"Segoe UI Variable"` | Font name |
| `osd.size` | `28` | Font size in points at 100 % scaling (6 to 200) |
| `osd.background` | `"#1f1f1fe6"` | Box color, `#RRGGBB` or `#RRGGBBAA` (the alpha makes the whole box see-through) |
| `osd.foreground` | `"#ffffff"` | Text color |
| `osd.corner` | `12` | Corner radius (0 to 100) |
| `keys` | see below | Shortcut to action |

`keys` maps a shortcut (`win`, `ctrl`, `alt`, `shift` plus a key: a letter, a digit, `f1`…`f24`, `left`, `right`, `up`, `down`, `space`, `enter`, `escape`, `tab`, `backspace`) to an action: `space N`, `move N`, `pause`, `reload` or `none`. Defaults: `win+1…9` → `space N`, `win+shift+1…9` → `move N`, `win+alt+s` → `pause`. Spaces refuses shortcuts that belong to Windows or the other aea tools (`Win+F`, `Win+Shift+C`, `Win+Shift+D`, `Ctrl+Shift+V`, `Win+Alt+V`, `Win+Alt+D`, `Win+Ctrl+Left/Right` and Tile's `Win+Alt+…` keys) and writes why to the log.

Spaces keeps `state.json` and `spaces.log` (rotated at 1 MB) next to the config.

#### Desktop folders

When you switch, Spaces points Windows' Desktop folder at the space's folder. Nothing is moved or hidden: each space simply shows a different folder.

- This is system-wide while a space is active: Save dialogs and apps that write to "Desktop" use the active space's folder.
- Your original Desktop path is saved once in `state.json`. Quitting Spaces, signing out or running `uninstall.ps1` puts it back. If Spaces is killed or crashes, the next start applies the active space again and a later quit restores it.
- Shortcuts in `C:\Users\Public\Desktop` (often installed "for all users", some need admin) show on every space.
- If your Desktop is in OneDrive (Known Folder Move), per-space folders are turned off and Spaces tells you; wallpaper, Desklet and apps still work. Spaces does not change OneDrive settings.
- Explorer may rearrange icons; their positions are not kept per space.
- If a space's folder changes (you renamed an `"auto"` space or changed `desktop`), the old folder and its files stay where they are. Spaces tells you the old path; move files yourself if you want them.

#### Desklet

With [Desklet](https://github.com/akiciemir/desklet) installed, `spaces[].desklet` names the layout Desklet shows on that space. Spaces writes the name to `%APPDATA%\Desklet\active_layout`; Desklet keeps one widget layout per name. If Desklet is not installed, this is skipped. Named layouts need a Desklet version that supports them.

#### Tile

[Tile](https://github.com/akiciemir/tile) and Spaces work together: Spaces picks the desktop, Tile arranges the windows on it. Their shortcuts do not overlap.

<a id="known-limits"></a>

### Known limits

- The wallpaper is set again on each switch, because on current Windows 11 builds a per-desktop wallpaper set by an app does not show. Task View previews therefore show the active space's wallpaper on every desktop.
- Moving a window to another desktop (with Spaces or by dragging in Task View) can leave its taskbar button without an icon. This is a Windows bug.
- Windows run as administrator cannot be moved by Spaces, because Spaces does not run as administrator.
- All monitors switch together; Windows has no per-monitor desktops.
- Windows' sliding animation stays.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="roadmap"></a>

## Roadmap

- [x] `Win+1…9` spaces on virtual desktops, move windows
- [x] Per-space wallpaper, Desktop folder, apps
- [x] Switch indicator, tray, live config
- [ ] Per-space Desklet layouts (needs Desklet named layouts)

See the [open issues](https://github.com/akiciemir/spaces/issues) for a full list of proposed features (and known issues).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="contributing"></a>

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'feat: add AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

### Top contributors:

<a href="https://github.com/akiciemir/spaces/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=akiciemir/spaces" alt="contrib.rocks image" />
</a>

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="license"></a>

## License

Distributed under the GPL-3.0 License. See [`LICENSE.md`](LICENSE.md) for more information.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="contact"></a>

## Contact

Emir Akıcı - [akici.is-a.dev](https://akici.is-a.dev) - [@akiciemir](https://github.com/akiciemir)

Project Link: [https://github.com/akiciemir/spaces](https://github.com/akiciemir/spaces)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="acknowledgments"></a>

## Acknowledgments

* [winvd / VirtualDesktopAccessor](https://github.com/Ciantic/VirtualDesktopAccessor)
* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Img Shields](https://shields.io)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

[contributors-shield]: https://img.shields.io/github/contributors/akiciemir/spaces.svg?style=for-the-badge
[contributors-url]: https://github.com/akiciemir/spaces/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/akiciemir/spaces.svg?style=for-the-badge
[forks-url]: https://github.com/akiciemir/spaces/network/members
[stars-shield]: https://img.shields.io/github/stars/akiciemir/spaces.svg?style=for-the-badge
[stars-url]: https://github.com/akiciemir/spaces/stargazers
[issues-shield]: https://img.shields.io/github/issues/akiciemir/spaces.svg?style=for-the-badge
[issues-url]: https://github.com/akiciemir/spaces/issues
[license-shield]: https://img.shields.io/github/license/akiciemir/spaces.svg?style=for-the-badge
[license-url]: https://github.com/akiciemir/spaces/blob/main/LICENSE.md
[Rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
