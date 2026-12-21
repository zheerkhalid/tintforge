<div align="center">

<img src="docs/assets/tintforge-icon.png" alt="TintForge logo" width="128" height="128" />

# TintForge

### See how Windows will look before you change it.

A Windows appearance customizer written in **Rust**.
Theme and accent colours, the taskbar, Start, File Explorer, the desktop, mouse pointers, effects and the lock screen, all in one place. Every option shows a live before/after picture, tells you in plain words what it does and exactly which value it writes, and waits for you to review the changes before anything is applied. Everything it changes can be undone, one change at a time or all at once.

<p>
  <img alt="Platform" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=for-the-badge&logo=windows11&logoColor=white" />
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-B7410E?style=for-the-badge&logo=rust&logoColor=white" />
  <img alt="License" src="https://img.shields.io/badge/License-MIT-8B7CFF?style=for-the-badge" />
  <img alt="EXE size" src="https://img.shields.io/badge/EXE-5.3%20MB-0D8076?style=for-the-badge" />
</p>

<p>
  <img alt="No code injection" src="https://img.shields.io/badge/code%20injection-none-10C98F?style=flat-square" />
  <img alt="No patched files" src="https://img.shields.io/badge/patched%20system%20files-none-10C98F?style=flat-square" />
  <img alt="Undo" src="https://img.shields.io/badge/every%20change-undoable-2DD4BF?style=flat-square" />
  <img alt="No admin" src="https://img.shields.io/badge/admin-not%20needed-2DD4BF?style=flat-square" />
  <img alt="No telemetry" src="https://img.shields.io/badge/telemetry-none-10C98F?style=flat-square" />
  <img alt="Tests" src="https://img.shields.io/badge/tests-26%20passing-10C98F?style=flat-square" />
  <img alt="Made by Zheer Khalid" src="https://img.shields.io/badge/made%20by-Zheer%20Khalid-FF5A4E?style=flat-square" />
</p>

[**Features**](#-features) ·
[**Screenshots**](#%EF%B8%8F-screenshots) ·
[**Download**](#-download) ·
[**Command line**](#%EF%B8%8F-command-line) ·
[**Limits**](#-good-to-know) ·
[**Changelog**](CHANGELOG.md) ·
[**Developer**](#-developer)

<img src="docs/screenshots/preview.png" alt="TintForge showing the taskbar alignment option with a before and after preview" width="900" />

</div>

---

> [!NOTE]
> **First release.** TintForge 1.0.0 was tested against a sandbox copy of the registry, never by changing a real PC's appearance. The values and Windows functions it uses are the documented or long-established ones, but some behaviour (for example the lock screen picture, the light/dark schedule task and the classic right-click menu on the newest Windows 11 updates) is **not tested yet** on real Windows. See [Good to know](#-good-to-know). Reports are welcome.

## ✨ Features

<table>
<tr>
<td width="50%" valign="top">

### 👀 See it before you apply it
- Every option is a **card** with a plain-language description and a **live before/after picture** of the part of Windows it changes: the taskbar, Start, a window, File Explorer, the desktop, the pointer or the lock screen
- **Hover** a choice to see it in the big preview on the right
- **What it changes**: the exact registry value (or Windows function), the old and the new value, and whether it works **right away, after an Explorer restart or after signing out**
- A **risk level** on every option

</td>
<td width="50%" valign="top">

### 📝 Review, apply, undo
- Clicking a choice only **stages** it. **Review N changes** shows the full diff; nothing is written until you click Apply
- Before writing, TintForge **saves every value it replaces**, and keeps a copy of a replaced desktop picture
- **History**: undo one change, one apply, or everything with **Restore everything I changed**
- Each write is read back; a value Windows refused or did not keep is reported, not recorded

</td>
</tr>
<tr>
<td valign="top">

### 🎨 Theme & colours, 🖥️ Desktop
- App mode and Windows mode (light or dark), and **light/dark on a schedule**
- **Accent colour** from 18 presets, a colour of your own or automatic from the wallpaper, on title bars and on Start and the taskbar
- Transparency effects
- Desktop picture and how it fits; desktop icons, This PC, Recycle Bin, your files, Network and Control Panel

</td>
<td valign="top">

### 📌 Taskbar & Start
- Alignment, Search, Task view, Widgets, News and interests, Chat
- Combine buttons, small buttons, badges, **seconds in the clock**, **End task** in the menu, auto-hide
- Start layout, recently opened files, most used apps, tips and recommendations, account notifications

</td>
</tr>
<tr>
<td valign="top">

### 📁 Explorer
- **File name extensions**, hidden and protected files
- Compact view, check boxes, full path in the title bar
- Where File Explorer opens, recent and frequent items, sync provider ads
- The **full right-click menu** on Windows 11

</td>
<td valign="top">

### 🖱️ Mouse, ✨ Effects, 🔒 Lock screen
- **Pointer style** from the schemes Windows ships, pointer size, speed, precision, trails, Ctrl to find it, snap to default, wheel lines, scroll inactive windows
- Animations, shadows, window contents while dragging, menu fades, selection rectangle, **ClearType**
- Lock screen picture, fun facts, notifications, and the sign-in screen background

</td>
</tr>
<tr>
<td valign="top">

### 🧭 Knows your Windows
- Reads your Windows build and **disables options and choices that build does not support**, with the reason, instead of writing values that do nothing
- Windows 10 (1809 and later) and Windows 11 (21H2 to 24H2 and later)

</td>
<td valign="top">

### 💾 Profiles and search
- Built-in starting points: Calm dark, Classic feel, Clean taskbar, Power user, and **Windows defaults**
- **Save your look** to a JSON file and load it on another PC. Loading a profile only stages its changes
- Search every option by name, description or registry value

</td>
</tr>
</table>

## 🖼️ Screenshots

<table>
<tr>
<td><img src="docs/screenshots/theme.png" alt="Theme and colours" /></td>
<td><img src="docs/screenshots/review.png" alt="Review changes" /></td>
</tr>
<tr>
<td align="center"><b>Theme & colours</b> with before/after previews</td>
<td align="center"><b>Review</b>: the exact values before anything is written</td>
</tr>
<tr>
<td><img src="docs/screenshots/history.png" alt="History" /></td>
<td><img src="docs/screenshots/explorer.png" alt="Explorer options" /></td>
</tr>
<tr>
<td align="center"><b>History</b> with undo per change</td>
<td align="center"><b>Explorer</b></td>
</tr>
<tr>
<td><img src="docs/screenshots/mouse.png" alt="Mouse and cursors" /></td>
<td><img src="docs/screenshots/start.png" alt="Start options" /></td>
</tr>
<tr>
<td align="center"><b>Mouse & cursors</b></td>
<td align="center"><b>Start</b></td>
</tr>
<tr>
<td><img src="docs/screenshots/lock.png" alt="Lock screen" /></td>
<td><img src="docs/screenshots/profiles.png" alt="Profiles" /></td>
</tr>
<tr>
<td align="center"><b>Lock screen</b></td>
<td align="center"><b>Profiles</b></td>
</tr>
<tr>
<td><img src="docs/screenshots/theme-light.png" alt="Light theme" /></td>
<td><img src="docs/screenshots/review-light.png" alt="Review, light theme" /></td>
</tr>
<tr>
<td align="center"><b>Light theme</b></td>
<td align="center"><b>Review</b> in the light theme</td>
</tr>
</table>

All screenshots are from `--demo` mode: the values, pictures and history are invented, and nothing on the PC was read or changed.

## 📥 Download

| File | What it is |
|---|---|
| [`TintForge-Setup.exe`](https://github.com/zheerkhalid/tintforge/releases/latest/download/TintForge-Setup.exe) | Installer for the current user. No administrator rights needed |
| [`TintForge-1.0.1-portable-x64.zip`](https://github.com/zheerkhalid/tintforge/releases/latest) | Portable: unzip anywhere. History and settings stay in the `data` folder next to the EXE |
| [`TintForge.exe`](https://github.com/zheerkhalid/tintforge/releases/latest/download/TintForge.exe) | The program on its own; data goes to `%APPDATA%\TintForge` |

Windows 10 (1809 or later) or 11, 64-bit. One EXE, nothing else to install.

## ⌨️ Command line

```text
TintForge.exe                       open the window
TintForge.exe --demo                invented values; nothing is read from or written to Windows
TintForge.exe --selftest            apply and undo every option in a sandbox registry key
                                    (HKCU\Software\TintForgeTest, deleted afterwards), then quit
TintForge.exe --home                print the data folder
TintForge.exe --version | --help
TintForge.exe --demo --screenshot shot.png [--view theme|taskbar|start|explorer|desktop|
              mouse|effects|lock|preview|review|history|profiles|settings|search] [--light]
TintForge.exe --auto-theme 07:00 19:00
                                    used by the schedule task: switch to light or dark for now
```

The `TINTFORGE_HOME` variable runs TintForge from another data folder.

## 📌 Good to know

- **How it changes Windows.** Only values Windows itself reads: your account's registry settings, two sign-in screen policies, and Windows' own functions (`SystemParametersInfo`, the lock screen API, Task Scheduler). It never injects code into Explorer or other programs, never patches system files and never replaces the shell, so a Windows update cannot leave a half-patched system behind. In return it cannot do what only injection can (a different Start menu, a taskbar on another edge of the screen on Windows 11, per-app colours).
- **Administrator rights** are needed only for the two sign-in screen options. Everything else works for your account alone.
- **Some changes need Explorer to restart** or a sign-out; the card and the review say which. Settings and tools has a **Restart Explorer** button.
- **Widgets on Windows 11 24H2 and later**: Windows protects that value, so the change may be refused. TintForge reports it rather than pretending it worked.
- **The full right-click menu** uses a per-user override that a late-2026 Windows 11 update stopped honouring on some builds. TintForge still offers it on Windows 11 and says so on the card.
- **Lock screen options** (fun facts, picture) depend on your edition and on whether Windows spotlight is on. The sign-in screen options are policies.
- **Light/dark schedule** adds one task for your account, `\TintForge\Light and dark schedule`, that runs TintForge at the times you pick and at sign-in. Turning it off deletes the task.
- **Uninstalling does not undo** appearance changes. Use History → Restore everything I changed first if you want them back. History stays in `%APPDATA%\TintForge`.
- **Nothing is sent anywhere.** No telemetry and no update check.

### Not tested yet (1.0.1)

Tested: every option's apply → read back → undo cycle against a sandbox registry key for Windows 10 22H2, Windows 11 23H2, 24H2 and Insider (26300) builds; build rules; history and undo chains; profiles; previews; and clicks on every page's controls with synthetic mouse input (demo and sandbox, two window sizes). 1.0.1 fixes option cards whose buttons could not be clicked in 1.0.0. **Not tested on a real PC** (this release was built without changing any real Windows settings):

- that Windows picks up each value right away (the settings broadcasts, Explorer restart, sign-out)
- accent colours on the taskbar and title bars, transparency, cursor schemes and size
- the Widgets value on 24H2 (protected by Windows), the full right-click menu on the newest updates
- the lock screen picture API from a desktop app, and the sign-in screen policies
- creating, running and removing the light/dark schedule task
- Restart Explorer, Refresh icons and Restart as administrator
- the installer

## 🏗️ Build from source

```powershell
git clone https://github.com/zheerkhalid/tintforge
cd tintforge
cargo build --release
# -> target\release\TintForge.exe
cargo test
```

`scripts\package.ps1` builds the EXE, the portable ZIP and the installer (with Inno Setup 6). The tests never touch your real settings: unit tests run against an in-memory system, and the registry tests write only under `HKCU\Software\TintForgeTest\<test>`, which each test deletes when it ends. They apply every option for several Windows builds, read the values back, undo them and check that everything is exactly as before.

The icon is drawn in code at build time. The C runtime is linked statically.

## 👨‍💻 Developer

<table>
<tr>
<td align="center" width="140">
  <a href="https://zheer.dev">
    <img src="docs/assets/zheer-logo.png" alt="Zheer Khalid logo" width="110" />
  </a>
</td>
<td>

**Designed and developed by [Zheer Khalid](https://zheer.dev)**

🌐 Website: **[zheer.dev](https://zheer.dev)**  
🐙 GitHub: **[@zheerkhalid](https://github.com/zheerkhalid)**  
🧩 Also by Zheer: **[ServeForge](https://github.com/zheerkhalid/serveforge)**, **[SnapForge](https://github.com/zheerkhalid/snapforge)**, **[PlayForge](https://github.com/zheerkhalid/playforge)**, **[ReelForge](https://github.com/zheerkhalid/reelforge)**, **[UnForge](https://github.com/zheerkhalid/unforge)**, **[KeepForge](https://github.com/zheerkhalid/keepforge)**, **[ShredForge](https://github.com/zheerkhalid/shredforge)**, **[BootForge](https://github.com/zheerkhalid/bootforge)**, **[WireForge](https://github.com/zheerkhalid/wireforge)**, **[TwinForge](https://github.com/zheerkhalid/twinforge)**, **[SpaceForge](https://github.com/zheerkhalid/spaceforge)**, **[RescueForge](https://github.com/zheerkhalid/rescueforge)**, **[FindForge](https://github.com/zheerkhalid/findforge)**, **[HourForge](https://github.com/zheerkhalid/hourforge)**, **[PulseForge](https://github.com/zheerkhalid/pulseforge)**, **[SocketForge](https://github.com/zheerkhalid/socketforge)** and **[HostForge](https://github.com/zheerkhalid/hostforge)**

If TintForge is useful to you, a ⭐ on the repo is appreciated.

</td>
</tr>
</table>

## 📄 License

MIT © 2026 [Zheer Khalid](https://zheer.dev). See [`LICENSE`](LICENSE).

<div align="center">
<sub>Built with 🦀 Rust and ❤️ by <a href="https://zheer.dev">zheer.dev</a></sub>
</div>
