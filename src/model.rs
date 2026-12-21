//! The vocabulary shared by the catalog, the engine, the history and the UI:
//! what an appearance option is, which values it changes and how.

use serde::{Deserialize, Serialize};

/// The two registry hives TintForge touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Hive {
    /// HKEY_CURRENT_USER: this account only, no administrator rights needed.
    CurrentUser,
    /// HKEY_LOCAL_MACHINE: every account, needs administrator rights.
    LocalMachine,
}

impl Hive {
    pub fn short(self) -> &'static str {
        match self {
            Hive::CurrentUser => "HKCU",
            Hive::LocalMachine => "HKLM",
        }
    }
}

/// A value as read from or written to Windows.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum RegValue {
    Dword(u32),
    String(String),
    /// REG_EXPAND_SZ (paths with %SystemRoot% and the like).
    ExpandString(String),
    Binary(Vec<u8>),
}

impl RegValue {
    pub fn as_u32(&self) -> Option<u32> {
        match self {
            RegValue::Dword(v) => Some(*v),
            RegValue::String(s) | RegValue::ExpandString(s) => s.trim().parse().ok(),
            RegValue::Binary(_) => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            RegValue::String(s) | RegValue::ExpandString(s) => Some(s),
            _ => None,
        }
    }

    /// Whether two values mean the same: strings compare without case, and
    /// REG_SZ and REG_EXPAND_SZ with the same text are the same.
    pub fn same(&self, other: &RegValue) -> bool {
        match (self.as_str(), other.as_str()) {
            (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
            _ => self == other,
        }
    }

    /// How the value is shown in the review diff and the history.
    pub fn show(&self) -> String {
        match self {
            RegValue::Dword(v) => format!("{v} (0x{v:08X})"),
            RegValue::String(s) => format!("\"{s}\""),
            RegValue::ExpandString(s) => format!("\"{s}\" (expandable)"),
            RegValue::Binary(b) => {
                let hex: Vec<String> = b.iter().take(12).map(|x| format!("{x:02X}")).collect();
                format!("hex {}{}", hex.join(" "), if b.len() > 12 { " …" } else { "" })
            }
        }
    }
}

/// A value, or `None` when it does not exist.
pub type Snap = Option<RegValue>;

pub fn snap_same(a: &Snap, b: &Snap) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.same(y),
        _ => false,
    }
}

pub fn show_snap(s: &Snap) -> String {
    match s {
        None => "not set".into(),
        Some(v) => v.show(),
    }
}

/// Values that Windows keeps behind an API rather than (only) in the
/// registry. TintForge reads and writes them only through that API, so
/// Windows updates its own copy and tells every app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Api {
    FontSmoothing,
    FontSmoothingType,
    ClientAreaAnimation,
    MinMaxAnimation,
    DragFullWindows,
    MenuAnimation,
    DropShadow,
    CursorShadow,
    MouseSpeed,
    MouseAccel,
    MouseTrails,
    SnapToDefault,
    WheelLines,
    MouseSonar,
    Wallpaper,
    TaskbarAutoHide,
    LockScreenImage,
    AutoThemeTask,
}

impl Api {
    pub const ALL: [Api; 18] = [
        Api::FontSmoothing,
        Api::FontSmoothingType,
        Api::ClientAreaAnimation,
        Api::MinMaxAnimation,
        Api::DragFullWindows,
        Api::MenuAnimation,
        Api::DropShadow,
        Api::CursorShadow,
        Api::MouseSpeed,
        Api::MouseAccel,
        Api::MouseTrails,
        Api::SnapToDefault,
        Api::WheelLines,
        Api::MouseSonar,
        Api::Wallpaper,
        Api::TaskbarAutoHide,
        Api::LockScreenImage,
        Api::AutoThemeTask,
    ];

    /// The API, as shown under "What it changes".
    pub fn describe(self) -> &'static str {
        match self {
            Api::FontSmoothing => "SystemParametersInfo SPI_SETFONTSMOOTHING",
            Api::FontSmoothingType => "SystemParametersInfo SPI_SETFONTSMOOTHINGTYPE",
            Api::ClientAreaAnimation => "SystemParametersInfo SPI_SETCLIENTAREAANIMATION",
            Api::MinMaxAnimation => "SystemParametersInfo SPI_SETANIMATION (iMinAnimate)",
            Api::DragFullWindows => "SystemParametersInfo SPI_SETDRAGFULLWINDOWS",
            Api::MenuAnimation => "SystemParametersInfo SPI_SETMENUANIMATION",
            Api::DropShadow => "SystemParametersInfo SPI_SETDROPSHADOW",
            Api::CursorShadow => "SystemParametersInfo SPI_SETCURSORSHADOW",
            Api::MouseSpeed => "SystemParametersInfo SPI_SETMOUSESPEED",
            Api::MouseAccel => "SystemParametersInfo SPI_SETMOUSE (acceleration)",
            Api::MouseTrails => "SystemParametersInfo SPI_SETMOUSETRAILS",
            Api::SnapToDefault => "SystemParametersInfo SPI_SETSNAPTODEFBUTTON",
            Api::WheelLines => "SystemParametersInfo SPI_SETWHEELSCROLLLINES",
            Api::MouseSonar => "SystemParametersInfo SPI_SETMOUSESONAR",
            Api::Wallpaper => "SystemParametersInfo SPI_SETDESKWALLPAPER",
            Api::TaskbarAutoHide => "SHAppBarMessage ABM_SETSTATE (ABS_AUTOHIDE)",
            Api::LockScreenImage => "Windows.System.UserProfile.LockScreen.SetImageFileAsync",
            Api::AutoThemeTask => "Task Scheduler: \\TintForge\\Light and dark schedule (your account)",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Api::FontSmoothing => "FontSmoothing",
            Api::FontSmoothingType => "FontSmoothingType",
            Api::ClientAreaAnimation => "ClientAreaAnimation",
            Api::MinMaxAnimation => "MinMaxAnimation",
            Api::DragFullWindows => "DragFullWindows",
            Api::MenuAnimation => "MenuAnimation",
            Api::DropShadow => "DropShadow",
            Api::CursorShadow => "CursorShadow",
            Api::MouseSpeed => "MouseSpeed",
            Api::MouseAccel => "MouseAccel",
            Api::MouseTrails => "MouseTrails",
            Api::SnapToDefault => "SnapToDefault",
            Api::WheelLines => "WheelLines",
            Api::MouseSonar => "MouseSonar",
            Api::Wallpaper => "Wallpaper",
            Api::TaskbarAutoHide => "TaskbarAutoHide",
            Api::LockScreenImage => "LockScreenImage",
            Api::AutoThemeTask => "AutoThemeTask",
        }
    }
}

/// Something on the PC an option changes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Target {
    /// A registry value. `name` empty = the key's (Default) value.
    Reg { hive: Hive, path: String, name: String },
    /// A registry key that is present (`Some("")`: `path\sub` exists with an
    /// empty default value) or absent (`None`: `path` is deleted with its subkeys).
    /// Only used for the classic context menu override.
    Key { hive: Hive, path: String, sub: String },
    /// A value behind a Windows API.
    Api { api: Api },
}

impl Target {
    pub fn reg(hive: Hive, path: &str, name: &str) -> Target {
        Target::Reg { hive, path: path.into(), name: name.into() }
    }

    pub fn hkcu(path: &str, name: &str) -> Target {
        Target::reg(Hive::CurrentUser, path, name)
    }

    pub fn api(api: Api) -> Target {
        Target::Api { api }
    }

    pub fn needs_admin(&self) -> bool {
        matches!(self, Target::Reg { hive: Hive::LocalMachine, .. } | Target::Key { hive: Hive::LocalMachine, .. })
    }

    /// A short technical description (shown under "What it changes").
    pub fn describe(&self) -> String {
        match self {
            Target::Reg { hive, path, name } => {
                let n = if name.is_empty() { "(Default)" } else { name };
                format!("{}\\{path}  ›  {n}", hive.short())
            }
            Target::Key { hive, path, sub } => format!("{}\\{path}\\{sub}  (key)", hive.short()),
            Target::Api { api } => api.describe().to_string(),
        }
    }
}

/// What Windows needs before a change shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Refresh {
    /// Tell every app that the colours changed (WM_SETTINGCHANGE "ImmersiveColorSet").
    Theme,
    /// Tell the taskbar its settings changed (WM_SETTINGCHANGE "TraySettings").
    Tray,
    /// Tell Explorer that shell settings changed (SHChangeNotify + WM_SETTINGCHANGE).
    Shell,
    /// Reload the mouse pointers (SPI_SETCURSORS).
    Cursors,
    /// Apply the wallpaper again so a new position is used.
    Wallpaper,
    /// WM_SETTINGCHANGE "Policy".
    Policy,
    /// Shows after Explorer restarts (TintForge offers a button; it never does it by itself).
    Explorer,
    /// Shows after signing out and in again.
    SignOut,
}

impl Refresh {
    /// Refreshes TintForge runs by itself after a change.
    pub fn automatic(self) -> bool {
        !matches!(self, Refresh::Explorer | Refresh::SignOut)
    }
}

/// When a change shows, in words.
pub fn takes_effect(refresh: &[Refresh]) -> &'static str {
    if refresh.contains(&Refresh::SignOut) {
        "After you sign out and back in"
    } else if refresh.contains(&Refresh::Explorer) {
        "After Explorer restarts (TintForge offers a button)"
    } else {
        "Right away"
    }
}

/// How careful to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Risk {
    /// A normal Windows setting, the same as flipping it in Settings.
    Low,
    /// Supported, but it hides something or makes Windows look unfamiliar.
    Medium,
    /// Can confuse or lock you out of a familiar control; read the note first.
    High,
}

impl Risk {
    pub fn label(self) -> &'static str {
        match self {
            Risk::Low => "Low risk",
            Risk::Medium => "Medium risk",
            Risk::High => "Take care",
        }
    }
}

/// The groups options are shown in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Category {
    Theme,
    Taskbar,
    Start,
    Explorer,
    Desktop,
    Mouse,
    Effects,
    Lock,
}

impl Category {
    pub const ALL: [Category; 8] = [
        Category::Theme,
        Category::Taskbar,
        Category::Start,
        Category::Explorer,
        Category::Desktop,
        Category::Mouse,
        Category::Effects,
        Category::Lock,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Category::Theme => "Theme & colours",
            Category::Taskbar => "Taskbar",
            Category::Start => "Start",
            Category::Explorer => "Explorer",
            Category::Desktop => "Desktop",
            Category::Mouse => "Mouse & cursors",
            Category::Effects => "Effects & fonts",
            Category::Lock => "Lock screen",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Category::Theme => "Light or dark, your accent colour and where it shows, and see-through surfaces.",
            Category::Taskbar => "Where the taskbar icons sit, which buttons it shows, and the clock.",
            Category::Start => "What the Start menu shows: pins, recommendations and recent files.",
            Category::Explorer => "File extensions, hidden files, spacing, where File Explorer opens and the right-click menu.",
            Category::Desktop => "Wallpaper and the icons on your desktop.",
            Category::Mouse => "Pointer style and size, speed, trails and the scroll wheel.",
            Category::Effects => "Animations, shadows and how text is smoothed.",
            Category::Lock => "The lock screen picture, what it shows, and the sign-in screen.",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Category::Theme => "theme",
            Category::Taskbar => "taskbar",
            Category::Start => "start",
            Category::Explorer => "explorer",
            Category::Desktop => "desktop",
            Category::Mouse => "mouse",
            Category::Effects => "effects",
            Category::Lock => "lock",
        }
    }

    pub fn from_key(k: &str) -> Option<Category> {
        Category::ALL.into_iter().find(|c| c.key() == k)
    }
}

/// Which Windows builds an option or a choice works on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Builds {
    pub min: u32,
    /// Inclusive; `u32::MAX` = no upper limit.
    pub max: u32,
    /// A range in between that does not have it (start inclusive, end exclusive).
    pub gap: (u32, u32),
}

pub const WIN11: u32 = 22000;
/// The newest Windows build TintForge's options were checked against. Newer
/// builds (Insider builds, or releases after this one) get the same options:
/// every rule is "from build N on", so they are treated as this build.
pub const NEWEST_KNOWN: u32 = 26100;

/// How the side rail names this Windows: the name line, and a note when the
/// build is newer than TintForge knows.
pub fn windows_label(build: u32, insider: bool) -> (String, Option<String>) {
    let name = match (build >= WIN11, insider) {
        (true, true) => "Windows 11 Insider",
        (true, false) => "Windows 11",
        (false, true) => "Windows 10 Insider",
        (false, false) => "Windows 10",
    };
    let note = (build > NEWEST_KNOWN).then(|| format!("Newer than TintForge knows: the options for build {NEWEST_KNOWN} are used."));
    (format!("{name} · build {build}"), note)
}

impl Builds {
    pub const ANY: Builds = Builds { min: 0, max: u32::MAX, gap: (0, 0) };

    pub const fn from(min: u32) -> Builds {
        Builds { min, max: u32::MAX, gap: (0, 0) }
    }

    pub const fn range(min: u32, max: u32) -> Builds {
        Builds { min, max, gap: (0, 0) }
    }

    pub const fn win10_only() -> Builds {
        Builds { min: 0, max: WIN11 - 1, gap: (0, 0) }
    }

    pub const fn win11() -> Builds {
        Builds::from(WIN11)
    }

    pub fn ok(&self, build: u32) -> bool {
        build >= self.min && build <= self.max && !(build >= self.gap.0 && build < self.gap.1)
    }

    /// In words, for options that do not work on this PC.
    pub fn describe(&self) -> String {
        let name = |b: u32| -> String {
            match b {
                0 => "any".into(),
                b if b < WIN11 => format!("Windows 10 build {b}"),
                22000 => "Windows 11 21H2".into(),
                22621 => "Windows 11 22H2".into(),
                22631 => "Windows 11 23H2".into(),
                26100 => "Windows 11 24H2".into(),
                b => format!("Windows 11 build {b}"),
            }
        };
        let mut parts = Vec::new();
        if self.min == WIN11 && self.max == u32::MAX {
            parts.push("Windows 11 only".to_string());
        } else if self.min == 0 && self.max == WIN11 - 1 {
            parts.push("Windows 10 only".to_string());
        } else {
            if self.min > 0 {
                parts.push(format!("needs {} or later", name(self.min)));
            }
            if self.max != u32::MAX {
                parts.push(format!("not after build {}", self.max));
            }
        }
        if self.gap.1 > self.gap.0 {
            parts.push(format!("not on builds {}–{}", self.gap.0, self.gap.1 - 1));
        }
        parts.join(", ")
    }
}

/// One value a choice writes.
#[derive(Clone, Debug, PartialEq)]
pub struct W {
    pub target: Target,
    pub val: Snap,
    /// When the value is missing, Windows behaves as if it were `val`.
    pub implicit: bool,
}

impl W {
    pub fn matches(&self, current: &Snap) -> bool {
        match current {
            None => self.val.is_none() || self.implicit,
            Some(c) => self.val.as_ref().is_some_and(|v| v.same(c)),
        }
    }
}

/// One of the values an option can take.
#[derive(Clone, Debug)]
pub struct Choice {
    /// Stable key used in profiles and the history ("on", "left", "#0078d4").
    pub key: String,
    pub label: String,
    pub writes: Vec<W>,
    pub builds: Builds,
}

/// The kinds of options.
#[derive(Clone, Debug)]
pub enum Kind {
    /// A fixed list of choices (a switch is two choices: "off" and "on").
    Choices(Vec<Choice>),
    /// The accent colour: "auto" or "#rrggbb".
    Accent,
    /// A picture file for the desktop (path, or "" for none).
    Wallpaper,
    /// A picture file for the lock screen.
    LockImage,
    /// The light/dark schedule: "off" or "HH:MM-HH:MM" (light from, dark from).
    Schedule,
}

/// Which mock the preview draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Desktop,
    Window,
    Taskbar,
    Clock,
    Start,
    Explorer,
    ContextMenu,
    Icons,
    Cursor,
    Mouse,
    Wheel,
    Text,
    Animation,
    Lock,
    SignIn,
}

/// One appearance option as the user sees it.
#[derive(Clone, Debug)]
pub struct Setting {
    /// Stable id used in profiles and the history, e.g. `taskbar.align`.
    pub id: &'static str,
    pub category: Category,
    pub title: &'static str,
    /// What it does, in plain language.
    pub desc: &'static str,
    /// Anything to know before changing it ("" when nothing).
    pub note: &'static str,
    pub kind: Kind,
    pub refresh: Vec<Refresh>,
    pub risk: Risk,
    pub builds: Builds,
    pub scene: Scene,
    /// The Windows default on this build (a choice key).
    pub default: String,
    /// Extra words search should find it by.
    pub keywords: &'static str,
}

impl Setting {
    pub fn choices(&self) -> &[Choice] {
        match &self.kind {
            Kind::Choices(c) => c,
            _ => &[],
        }
    }

    pub fn needs_admin(&self) -> bool {
        self.choices().iter().any(|c| c.writes.iter().any(|w| w.target.needs_admin()))
    }

    /// Lower-case text that search matches against.
    pub fn haystack(&self) -> String {
        let mut s = format!("{} {} {} {} {} {}", self.title, self.desc, self.note, self.category.title(), self.id, self.keywords);
        for c in self.choices() {
            s.push(' ');
            s.push_str(&c.label);
            for w in &c.writes {
                if let Target::Reg { name, .. } = &w.target {
                    s.push(' ');
                    s.push_str(name);
                }
            }
        }
        s.to_lowercase()
    }
}
