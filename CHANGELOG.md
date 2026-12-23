# Changelog

All notable changes to TintForge are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [1.0.2] - 2026-12-23

### Fixed

- **History is never lost to a damaged file.** The file is kept under another name and the copy made
  before the last change is used; before, the next change wrote over it. Two TintForge windows no
  longer overwrite each other's history.
- Undoing older entries while a newer one stays keeps the very first value, so undoing the newer one
  later goes all the way back.
- When Windows keeps another value than the one written, that is still reported, and now also
  recorded in History so it can be undone.
- **Restart Explorer** no longer opens an extra File Explorer window, and leaves the Explorer of
  other people signed in to the PC alone.
- **Pointer schemes**: the Windows default was listed twice (as "Windows Aero" too) and could show as
  "Set another way". The large variants have the names Windows itself uses.
- Pointer speed and wheel lines between the listed choices show their value, such as "Custom (5 of
  20)". Any length of pointer trail counts as on. "Combine taskbar buttons" is recognised when only
  the main taskbar's value is set.
- **Switching the light and dark schedule on** also sets the look for the time it is now, not only
  from the next switch on. Uninstalling TintForge removes the schedule's task.
- "Restart as administrator" takes the staged changes along.
- Choices that cannot be applied stay in Review with the reason, instead of "Nothing to change".
- The preview follows the pointer at once, clearing a search returns to the page of the option shown
  on the right, and using any control on a card shows that option on the right.
- A new pointer size is handed to Windows directly, so that it should not need a new sign-in.

## [1.0.1] - 2026-12-21

### Fixed

- **Option cards could not be clicked.** In 1.0.0 the click area that selects a whole card was
  placed on top of the card's own buttons, so clicking a choice (for example Taskbar alignment:
  Left), "Details ›" or "Unstage" on a card did nothing and no change could be staged. The card's
  click area now sits behind its buttons. This affected every category page and search results;
  the detail pane on the right, Review, History, Profiles and Settings were not affected.
- Windows builds newer than TintForge knows (such as Insider build 26300) get the options of
  build 26100, and the side rail now says so plainly.

### Changed

- The side rail's footer is plain information in muted colours: "Windows 11 Insider · build
  26300" (with a note for builds newer than TintForge knows) and "Safe way of working" with a
  shield; hover it for how TintForge changes settings (no code injection, no patched files).

### Tests

- New UI tests (egui_kittest) click the real window code with synthetic pointer input and check
  that the change is staged: every category page, search results, the detail pane, "Details ›",
  Profiles, Review, Settings and History (apply and undo in a sandbox registry key), for the demo
  and for a sandboxed PC, at 1440×880 and 1920×1140, on builds 26100 and 26300.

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
