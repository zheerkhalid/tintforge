# Changelog

All notable changes to TintForge are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-21

First release.

### Added

- **Over 60 appearance options** (65 on Windows 11 24H2, 60 on Windows 10) in eight categories: Theme & colours, Taskbar, Start, Explorer,
  Desktop, Mouse & cursors, Effects & fonts and Lock screen.
- **See it first**: every option is a card with a plain-language description and a live
  before/after picture of the part of Windows it changes. Hovering a choice previews it.
- **What it changes**: the exact registry value or Windows function, the old and the new value,
  when it takes effect (right away, after an Explorer restart or after signing out) and a risk level.
- **Staged changes**: nothing is written until you open "Review N changes", read the diff and
  click Apply.
- **History with undo**: before writing, TintForge saves the value each change replaces (and a
  copy of a replaced desktop picture). Undo one change, one apply, or everything with
  "Restore everything I changed".
- **Follows your Windows build**: options and choices that your version of Windows does not
  support are shown as unavailable rather than written. Windows 10 (1809 and later) and
  Windows 11.
- **Profiles**: four built-in starting points, Windows defaults, and your own look saved to and
  loaded from a JSON file. Loading a profile only stages its changes.
- **Light and dark on a schedule** through one Task Scheduler task for your account.
- Search across every option, light and dark themes (following Windows by default) and High Contrast.
- `--demo`, `--screenshot`, `--selftest` (sandbox registry only) and `--help`.
