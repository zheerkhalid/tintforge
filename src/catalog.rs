//! Every appearance option TintForge offers, with the exact values it writes.
//!
//! Only supported means: values that Windows itself reads from the current
//! user's registry (and two documented sign-in screen policies), plus
//! SystemParametersInfo, SHAppBarMessage, the WinRT lock screen API and Task
//! Scheduler. No code injection, no patched system files, no shell replacement.

use crate::accent;
use crate::backend::System;
use crate::model::*;

pub const ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
pub const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
pub const PERS: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
pub const DWM: &str = r"Software\Microsoft\Windows\DWM";
pub const DESK: &str = r"Control Panel\Desktop";
pub const CURSORS: &str = r"Control Panel\Cursors";
pub const SCHEMES: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes";
pub const CDM: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
pub const SEARCH: &str = r"Software\Microsoft\Windows\CurrentVersion\Search";
pub const FEEDS: &str = r"Software\Microsoft\Windows\CurrentVersion\Feeds";
pub const DESK_ICONS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel";
pub const POLICY_SYSTEM: &str = r"SOFTWARE\Policies\Microsoft\Windows\System";
pub const CLASSIC_MENU: &str = r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";

/// The pointer roles, in the order Windows lists them in a scheme.
pub const CURSOR_ROLES: [&str; 17] =
    ["Arrow", "Help", "AppStarting", "Wait", "Crosshair", "IBeam", "NWPen", "No", "SizeNS", "SizeWE", "SizeNWSE", "SizeNESW", "SizeAll", "UpArrow", "Hand", "Pin", "Person"];

fn dw(v: u32) -> Snap {
    Some(RegValue::Dword(v))
}

fn sz(v: &str) -> Snap {
    Some(RegValue::String(v.into()))
}

fn w(t: Target, val: Snap) -> W {
    W { target: t, val, implicit: false }
}

/// The value Windows behaves as if set when it is missing.
fn wi(t: Target, val: Snap) -> W {
    W { target: t, val, implicit: true }
}

fn ch(key: &str, label: &str, writes: Vec<W>) -> Choice {
    Choice { key: key.into(), label: label.into(), writes, builds: Builds::ANY }
}

fn ch_b(key: &str, label: &str, writes: Vec<W>, builds: Builds) -> Choice {
    Choice { key: key.into(), label: label.into(), writes, builds }
}

/// A switch on one DWORD. `default_on` says which side a missing value means.
fn switch(t: Target, off: u32, on: u32, default_on: bool) -> Vec<Choice> {
    vec![
        ch("off", "Off", vec![W { target: t.clone(), val: dw(off), implicit: !default_on }]),
        ch("on", "On", vec![W { target: t, val: dw(on), implicit: default_on }]),
    ]
}

/// A switch whose "on" side is a value and "off" side is no value (policies).
fn policy_switch(t: Target, label_off: &str, label_on: &str) -> Vec<Choice> {
    vec![ch("off", label_off, vec![wi(t.clone(), None)]), ch("on", label_on, vec![w(t, dw(1))])]
}

/// A switch on an API value (0 / 1).
fn api_switch(api: Api) -> Vec<Choice> {
    vec![ch("off", "Off", vec![w(Target::api(api), dw(0))]), ch("on", "On", vec![w(Target::api(api), dw(1))])]
}

fn adv(name: &str) -> Target {
    Target::hkcu(ADV, name)
}

struct B(Setting);

impl B {
    fn note(mut self, n: &'static str) -> B {
        self.0.note = n;
        self
    }
    fn risk(mut self, r: Risk) -> B {
        self.0.risk = r;
        self
    }
    fn refresh(mut self, r: &[Refresh]) -> B {
        self.0.refresh = r.to_vec();
        self
    }
    fn builds(mut self, b: Builds) -> B {
        self.0.builds = b;
        self
    }
    fn kw(mut self, k: &'static str) -> B {
        self.0.keywords = k;
        self
    }
}

fn opt(id: &'static str, category: Category, title: &'static str, desc: &'static str, kind: Kind, default: &str, scene: Scene) -> B {
    B(Setting { id, category, title, desc, note: "", kind, refresh: Vec::new(), risk: Risk::Low, builds: Builds::ANY, scene, default: default.into(), keywords: "" })
}

/// Builds the catalog for this PC. Pointer schemes are read from the system
/// (HKLM, read only) and the current user's own schemes.
pub fn build(sys: &dyn System) -> Vec<Setting> {
    let b = sys.build();
    let win11 = b >= WIN11;
    use Category as C;
    use Refresh as R;
    let mut v: Vec<B> = Vec::new();

    // ------------------------------------------------------------ Theme & colours
    v.push(
        opt(
            "theme.apps",
            C::Theme,
            "App mode: light or dark",
            "Whether apps such as File Explorer, Settings and Notepad use a light or a dark look. Apps that follow Windows switch with it.",
            Kind::Choices(vec![
                ch("light", "Light", vec![wi(Target::hkcu(PERS, "AppsUseLightTheme"), dw(1))]),
                ch("dark", "Dark", vec![w(Target::hkcu(PERS, "AppsUseLightTheme"), dw(0))]),
            ]),
            "light",
            Scene::Window,
        )
        .refresh(&[R::Theme])
        .builds(Builds::from(14393))
        .kw("dark mode night theme colour color"),
    );
    v.push(
        opt(
            "theme.system",
            C::Theme,
            "Windows mode: light or dark",
            "The look of the taskbar, Start, the notification centre and other parts of Windows itself.",
            Kind::Choices(vec![
                ch("light", "Light", vec![W { target: Target::hkcu(PERS, "SystemUsesLightTheme"), val: dw(1), implicit: win11 }]),
                ch("dark", "Dark", vec![W { target: Target::hkcu(PERS, "SystemUsesLightTheme"), val: dw(0), implicit: !win11 }]),
            ]),
            if win11 { "light" } else { "dark" },
            Scene::Desktop,
        )
        .refresh(&[R::Theme])
        .builds(Builds::from(18362))
        .kw("dark mode taskbar start night"),
    );
    v.push(
        opt(
            "theme.schedule",
            C::Theme,
            "Switch light and dark on a schedule",
            "Light during the day, dark in the evening. TintForge adds one task for your account to Task Scheduler that switches app mode and Windows mode at the times you pick. If the PC was off at that time, it switches when you next sign in.",
            Kind::Schedule,
            "off",
            Scene::Desktop,
        )
        .builds(Builds::from(18362))
        .note("The task runs TintForge.exe from where it is now. If you move or uninstall TintForge, turn the schedule off first (or undo it in History).")
        .kw("auto dark mode automatic night sunset time timer"),
    );
    v.push(
        opt(
            "theme.accent",
            C::Theme,
            "Accent colour",
            "The colour of buttons, links, switches and selections, and (if you turn them on below) of title bars and the taskbar.",
            Kind::Accent,
            accent::DEFAULT,
            Scene::Window,
        )
        .refresh(&[R::Theme, R::Explorer])
        .note("Apps take the new colour at once; Start and the taskbar may only show it after Explorer restarts.")
        .kw("color colour highlight accent palette"),
    );
    v.push(
        opt(
            "theme.accent_titlebars",
            C::Theme,
            "Accent colour on title bars and window borders",
            "Paints the title bar and the thin border of the active window in your accent colour instead of white or black.",
            Kind::Choices(switch(Target::hkcu(DWM, "ColorPrevalence"), 0, 1, false)),
            "off",
            Scene::Window,
        )
        .refresh(&[R::Theme])
        .kw("title bar border colour color"),
    );
    v.push(
        opt(
            "theme.accent_taskbar",
            C::Theme,
            "Accent colour on Start and taskbar",
            "Tints the taskbar, Start and the notification centre with your accent colour.",
            Kind::Choices(switch(Target::hkcu(PERS, "ColorPrevalence"), 0, 1, false)),
            "off",
            Scene::Desktop,
        )
        .refresh(&[R::Theme])
        .note("Windows shows it only while Windows mode is dark.")
        .kw("taskbar colour color start"),
    );
    v.push(
        opt(
            "theme.transparency",
            C::Theme,
            "Transparency effects",
            "Lets the taskbar, Start and some window backgrounds show a soft, blurred hint of what is behind them. Off makes them solid.",
            Kind::Choices(switch(Target::hkcu(PERS, "EnableTransparency"), 0, 1, true)),
            "on",
            Scene::Desktop,
        )
        .refresh(&[R::Theme])
        .kw("acrylic mica blur glass translucent"),
    );

    // ------------------------------------------------------------ Taskbar
    v.push(
        opt(
            "taskbar.align",
            C::Taskbar,
            "Taskbar alignment",
            "Put the Start button and your app icons in the middle of the taskbar, or on the left like earlier versions of Windows.",
            Kind::Choices(vec![ch("center", "Centre", vec![wi(adv("TaskbarAl"), dw(1))]), ch("left", "Left", vec![w(adv("TaskbarAl"), dw(0))])]),
            "center",
            Scene::Taskbar,
        )
        .builds(Builds::win11())
        .refresh(&[R::Tray])
        .kw("left center centre start button position"),
    );
    let search_default = if (WIN11..22621).contains(&b) { "icon" } else { "box" };
    v.push(
        opt(
            "taskbar.search",
            C::Taskbar,
            "Search on the taskbar",
            "Show search as a box you can type in, as an icon, as an icon with a label, or not at all. Pressing the Windows key and typing still searches.",
            Kind::Choices(vec![
                ch("hidden", "Hidden", vec![w(Target::hkcu(SEARCH, "SearchboxTaskbarMode"), dw(0))]),
                ch("icon", "Icon only", vec![W { target: Target::hkcu(SEARCH, "SearchboxTaskbarMode"), val: dw(1), implicit: search_default == "icon" }]),
                ch("box", "Search box", vec![W { target: Target::hkcu(SEARCH, "SearchboxTaskbarMode"), val: dw(2), implicit: search_default == "box" }]),
                ch_b("label", "Icon and label", vec![w(Target::hkcu(SEARCH, "SearchboxTaskbarMode"), dw(3))], Builds::from(22631)),
            ]),
            search_default,
            Scene::Taskbar,
        )
        .refresh(&[R::Tray])
        .kw("search box cortana"),
    );
    v.push(
        opt(
            "taskbar.taskview",
            C::Taskbar,
            "Task view button",
            "The button that shows all open windows and your virtual desktops. Win+Tab still works when it is hidden.",
            Kind::Choices(switch(adv("ShowTaskViewButton"), 0, 1, true)),
            "on",
            Scene::Taskbar,
        )
        .refresh(&[R::Tray])
        .kw("virtual desktops timeline"),
    );
    v.push(
        opt(
            "taskbar.widgets",
            C::Taskbar,
            "Widgets button",
            "The weather and news button on the taskbar that opens the Widgets board.",
            Kind::Choices(switch(adv("TaskbarDa"), 0, 1, true)),
            "on",
            Scene::Taskbar,
        )
        .builds(Builds::win11())
        .refresh(&[R::Tray])
        .note("Windows 11 24H2 and later protect this value: Windows usually refuses the change for apps not made by Microsoft. If Apply fails, use Settings › Personalization › Taskbar instead. TintForge never works around the protection.")
        .kw("weather news widgets board"),
    );
    v.push(
        opt(
            "taskbar.news",
            C::Taskbar,
            "News and interests",
            "The weather and news button on the Windows 10 taskbar.",
            Kind::Choices(vec![
                ch("full", "Icon and text", vec![wi(Target::hkcu(FEEDS, "ShellFeedsTaskbarViewMode"), dw(0))]),
                ch("icon", "Icon only", vec![w(Target::hkcu(FEEDS, "ShellFeedsTaskbarViewMode"), dw(1))]),
                ch("off", "Off", vec![w(Target::hkcu(FEEDS, "ShellFeedsTaskbarViewMode"), dw(2))]),
            ]),
            "full",
            Scene::Taskbar,
        )
        .builds(Builds::range(19041, WIN11 - 1))
        .refresh(&[R::Tray])
        .note("Recent Windows 10 updates may refuse this change for apps not made by Microsoft. If Apply fails, right-click the taskbar › News and interests.")
        .kw("weather news feeds"),
    );
    v.push(
        opt(
            "taskbar.chat",
            C::Taskbar,
            "Chat (Teams) button",
            "The Microsoft Teams chat button that early Windows 11 versions put on the taskbar.",
            Kind::Choices(switch(adv("TaskbarMn"), 0, 1, true)),
            "on",
            Scene::Taskbar,
        )
        .builds(Builds::range(WIN11, 22630))
        .refresh(&[R::Tray])
        .kw("teams chat meet"),
    );
    v.push(
        opt(
            "taskbar.combine",
            C::Taskbar,
            "Combine taskbar buttons",
            "Whether several windows of the same app share one taskbar button, or each window gets its own button with its title.",
            Kind::Choices(vec![
                ch("always", "Always, hide labels", vec![wi(adv("TaskbarGlomLevel"), dw(0)), wi(adv("MMTaskbarGlomLevel"), dw(0))]),
                ch("full", "When the taskbar is full", vec![w(adv("TaskbarGlomLevel"), dw(1)), wi(adv("MMTaskbarGlomLevel"), dw(1))]),
                ch("never", "Never", vec![w(adv("TaskbarGlomLevel"), dw(2)), wi(adv("MMTaskbarGlomLevel"), dw(2))]),
            ]),
            "always",
            Scene::Taskbar,
        )
        .builds(Builds { min: 0, max: u32::MAX, gap: (WIN11, 22631) })
        .refresh(&[R::Tray])
        .kw("labels group ungroup never combine glom"),
    );
    v.push(
        opt(
            "taskbar.smallicons",
            C::Taskbar,
            "Small taskbar buttons",
            "A thinner taskbar with smaller icons, so more fits on the screen.",
            Kind::Choices(switch(adv("TaskbarSmallIcons"), 0, 1, false)),
            "off",
            Scene::Taskbar,
        )
        .builds(Builds::win10_only())
        .refresh(&[R::Tray])
        .kw("size small thin"),
    );
    v.push(
        opt(
            "taskbar.badges",
            C::Taskbar,
            "Badges on taskbar buttons",
            "The small counters on app buttons, such as the number of unread emails.",
            Kind::Choices(switch(adv("TaskbarBadges"), 0, 1, true)),
            "on",
            Scene::Taskbar,
        )
        .refresh(&[R::Tray])
        .kw("notification badge counter unread"),
    );
    v.push(
        opt(
            "taskbar.seconds",
            C::Taskbar,
            "Seconds in the taskbar clock",
            "Shows seconds in the clock next to the date (12:34:56).",
            Kind::Choices(switch(adv("ShowSecondsInSystemClock"), 0, 1, false)),
            "off",
            Scene::Clock,
        )
        .builds(Builds { min: 14393, max: u32::MAX, gap: (WIN11, 22621) })
        .refresh(if win11 { &[R::Tray] } else { &[R::Explorer] })
        .note("Uses a little more power, because the clock redraws every second. Windows 11 22H2 needs update KB5027303 (June 2023) or later.")
        .kw("clock time seconds"),
    );
    v.push(
        opt(
            "taskbar.endtask",
            C::Taskbar,
            "End task in the taskbar menu",
            "Adds \"End task\" when you right-click an app on the taskbar, to close an app that stopped responding without opening Task Manager.",
            Kind::Choices(switch(Target::hkcu(&format!(r"{ADV}\TaskbarDeveloperSettings"), "TaskbarEndTask"), 0, 1, false)),
            "off",
            Scene::Taskbar,
        )
        .builds(Builds::from(22631))
        .refresh(&[R::Tray])
        .note("Ending a task closes the app without asking to save.")
        .kw("kill close frozen not responding"),
    );
    v.push(
        opt(
            "taskbar.autohide",
            C::Taskbar,
            "Hide the taskbar automatically",
            "The taskbar slides away until you move the pointer to the bottom of the screen, which gives apps the full height.",
            Kind::Choices(api_switch(Api::TaskbarAutoHide)),
            "off",
            Scene::Taskbar,
        )
        .kw("auto hide autohide"),
    );

    // ------------------------------------------------------------ Start
    v.push(
        opt(
            "start.layout",
            C::Start,
            "Start layout",
            "Share the space in Start between your pinned apps and the Recommended list: more of one means less of the other.",
            Kind::Choices(vec![
                ch("default", "Default", vec![wi(adv("Start_Layout"), dw(0))]),
                ch("pins", "More pins", vec![w(adv("Start_Layout"), dw(1))]),
                ch("recs", "More recommendations", vec![w(adv("Start_Layout"), dw(2))]),
            ]),
            "default",
            Scene::Start,
        )
        .builds(Builds::from(22621))
        .note("The redesigned Start menu that Windows 11 began rolling out in late 2025 may ignore this setting.")
        .kw("pins recommended rows"),
    );
    v.push(
        opt(
            "start.recent_files",
            C::Start,
            "Recent files in Start, Explorer and jump lists",
            "Shows files you opened recently in Start's Recommended list, in File Explorer's Home and in the right-click lists of taskbar apps.",
            Kind::Choices(switch(adv("Start_TrackDocs"), 0, 1, true)),
            "on",
            Scene::Start,
        )
        .kw("recommended recent documents jump list history"),
    );
    v.push(
        opt(
            "start.most_used",
            C::Start,
            "Most used apps",
            "Lets Start show the apps you open most often.",
            Kind::Choices(switch(adv("Start_TrackProgs"), 0, 1, true)),
            "on",
            Scene::Start,
        )
        .kw("frequent apps"),
    );
    v.push(
        opt(
            "start.tips",
            C::Start,
            "Tips, shortcuts and new apps in Recommended",
            "Lets Windows put tips, app suggestions and newly installed apps in Start's Recommended list.",
            Kind::Choices(switch(adv("Start_IrisRecommendations"), 0, 1, true)),
            "on",
            Scene::Start,
        )
        .builds(Builds::from(22621))
        .kw("recommendations suggestions iris"),
    );
    v.push(
        opt(
            "start.account",
            C::Start,
            "Account notifications in Start",
            "Reminders about your Microsoft account (for example backing up) shown on your picture in Start.",
            Kind::Choices(switch(adv("Start_AccountNotifications"), 0, 1, true)),
            "on",
            Scene::Start,
        )
        .builds(Builds::from(22631))
        .kw("microsoft account badge"),
    );
    v.push(
        opt(
            "start.suggestions10",
            C::Start,
            "Suggestions in Start",
            "Lets Windows 10 show suggested apps in the Start menu from time to time.",
            Kind::Choices(switch(Target::hkcu(CDM, "SubscribedContent-338388Enabled"), 0, 1, true)),
            "on",
            Scene::Start,
        )
        .builds(Builds::win10_only())
        .kw("ads suggested apps"),
    );

    // ------------------------------------------------------------ Explorer
    v.push(
        opt(
            "explorer.ext",
            C::Explorer,
            "Show file name extensions",
            "Shows the end of file names, such as .pdf or .exe, so you can tell what a file really is. This helps spot fake files like invoice.pdf.exe.",
            Kind::Choices(vec![ch("hide", "Hide", vec![wi(adv("HideFileExt"), dw(1))]), ch("show", "Show", vec![w(adv("HideFileExt"), dw(0))])]),
            "hide",
            Scene::Explorer,
        )
        .refresh(&[R::Shell])
        .kw("extension file type .exe"),
    );
    v.push(
        opt(
            "explorer.hidden",
            C::Explorer,
            "Show hidden files and folders",
            "Shows files and folders that are marked hidden, such as AppData, slightly faded.",
            Kind::Choices(vec![ch("hide", "Hide", vec![wi(adv("Hidden"), dw(2))]), ch("show", "Show", vec![w(adv("Hidden"), dw(1))])]),
            "hide",
            Scene::Explorer,
        )
        .refresh(&[R::Shell])
        .kw("hidden appdata dot files"),
    );
    v.push(
        opt(
            "explorer.superhidden",
            C::Explorer,
            "Show protected operating system files",
            "Also shows files Windows protects because it needs them, such as desktop.ini and parts of the boot files.",
            Kind::Choices(switch(adv("ShowSuperHidden"), 0, 1, false)),
            "off",
            Scene::Explorer,
        )
        .risk(Risk::Medium)
        .refresh(&[R::Shell])
        .note("Deleting or moving these files can stop Windows or apps from working. Turn it back off when you are done.")
        .kw("system files protected desktop.ini"),
    );
    v.push(
        opt(
            "explorer.compact",
            C::Explorer,
            "Compact view",
            "Less space between files and folders in File Explorer, so more fit on the screen. Handy with a mouse; harder with touch.",
            Kind::Choices(switch(adv("UseCompactMode"), 0, 1, false)),
            "off",
            Scene::Explorer,
        )
        .builds(Builds::win11())
        .refresh(&[R::Shell])
        .kw("spacing density padding"),
    );
    v.push(
        opt(
            "explorer.launchto",
            C::Explorer,
            "Open File Explorer to",
            "The place a new File Explorer window shows first.",
            Kind::Choices(vec![
                ch("thispc", "This PC", vec![w(adv("LaunchTo"), dw(1))]),
                ch("home", if win11 { "Home" } else { "Quick access" }, vec![wi(adv("LaunchTo"), dw(2))]),
                ch_b("downloads", "Downloads", vec![w(adv("LaunchTo"), dw(3))], Builds::from(22631)),
            ]),
            "home",
            Scene::Explorer,
        )
        .kw("this pc quick access home downloads start folder"),
    );
    v.push(
        opt(
            "explorer.classic_menu",
            C::Explorer,
            "Full right-click menu",
            "Windows 11 shows a short right-click menu and hides the rest under \"Show more options\". This brings back the full, classic menu straight away.",
            Kind::Choices(vec![
                ch("new", "Windows 11 menu", vec![wi(Target::Key { hive: Hive::CurrentUser, path: CLASSIC_MENU.into(), sub: "InprocServer32".into() }, None)]),
                ch("classic", "Full classic menu", vec![w(Target::Key { hive: Hive::CurrentUser, path: CLASSIC_MENU.into(), sub: "InprocServer32".into() }, sz(""))]),
            ]),
            "new",
            Scene::ContextMenu,
        )
        .builds(Builds::win11())
        .refresh(&[R::Explorer])
        .note("Uses a per-user COM override that Microsoft does not document. The November 2026 update (KB5132061) stops it from working on some builds; Shift+right-click always opens the full menu.")
        .kw("context menu show more options classic right click"),
    );
    v.push(
        opt(
            "explorer.checkboxes",
            C::Explorer,
            "Check boxes to select items",
            "Shows a check box next to files and folders, to select several without holding Ctrl.",
            Kind::Choices(switch(adv("AutoCheckSelect"), 0, 1, false)),
            "off",
            Scene::Explorer,
        )
        .refresh(&[R::Shell])
        .kw("select checkbox touch"),
    );
    v.push(
        opt(
            "explorer.fullpath",
            C::Explorer,
            "Full path in the title bar",
            "Shows the whole folder path (C:\\Users\\…\\Documents) as the window title instead of just the folder name.",
            Kind::Choices(switch(Target::hkcu(&format!(r"{EXPLORER}\CabinetState"), "FullPath"), 0, 1, false)),
            "off",
            Scene::Explorer,
        )
        .refresh(&[R::Shell])
        .kw("path title address"),
    );
    v.push(
        opt(
            "explorer.recent",
            C::Explorer,
            "Recent files in Home",
            "Shows the files you used recently in File Explorer's Home (Quick access on Windows 10).",
            Kind::Choices(switch(Target::hkcu(EXPLORER, "ShowRecent"), 0, 1, true)),
            "on",
            Scene::Explorer,
        )
        .refresh(&[R::Shell])
        .kw("quick access home recent"),
    );
    v.push(
        opt(
            "explorer.frequent",
            C::Explorer,
            "Frequent folders in Home",
            "Shows the folders you open most in File Explorer's Home (Quick access on Windows 10).",
            Kind::Choices(switch(Target::hkcu(EXPLORER, "ShowFrequent"), 0, 1, true)),
            "on",
            Scene::Explorer,
        )
        .refresh(&[R::Shell])
        .kw("quick access frequent pinned"),
    );
    v.push(
        opt(
            "explorer.sync_tips",
            C::Explorer,
            "Tips from OneDrive and other sync apps",
            "Lets sync apps such as OneDrive show offers and tips at the top of File Explorer windows.",
            Kind::Choices(switch(adv("ShowSyncProviderNotifications"), 0, 1, true)),
            "on",
            Scene::Explorer,
        )
        .refresh(&[R::Shell])
        .kw("onedrive ads banner"),
    );

    // ------------------------------------------------------------ Desktop
    v.push(
        opt(
            "desktop.wallpaper",
            C::Desktop,
            "Desktop picture",
            "The picture behind your desktop icons and windows. Pick any JPEG, PNG or BMP file.",
            Kind::Wallpaper,
            "",
            Scene::Desktop,
        )
        .note("TintForge keeps a copy of the current picture in its own folder, so undo can put it back even after Windows replaces its cached copy.")
        .kw("background wallpaper picture photo image"),
    );
    v.push(
        opt(
            "desktop.wallpaper_fit",
            C::Desktop,
            "Picture position",
            "How the desktop picture fills the screen when its shape does not match.",
            Kind::Choices(vec![
                ch("fill", "Fill", vec![wi(Target::hkcu(DESK, "WallpaperStyle"), sz("10")), wi(Target::hkcu(DESK, "TileWallpaper"), sz("0"))]),
                ch("fit", "Fit", vec![w(Target::hkcu(DESK, "WallpaperStyle"), sz("6")), wi(Target::hkcu(DESK, "TileWallpaper"), sz("0"))]),
                ch("stretch", "Stretch", vec![w(Target::hkcu(DESK, "WallpaperStyle"), sz("2")), wi(Target::hkcu(DESK, "TileWallpaper"), sz("0"))]),
                ch("tile", "Tile", vec![w(Target::hkcu(DESK, "WallpaperStyle"), sz("0")), w(Target::hkcu(DESK, "TileWallpaper"), sz("1"))]),
                ch("center", "Centre", vec![w(Target::hkcu(DESK, "WallpaperStyle"), sz("0")), wi(Target::hkcu(DESK, "TileWallpaper"), sz("0"))]),
                ch("span", "Span across screens", vec![w(Target::hkcu(DESK, "WallpaperStyle"), sz("22")), wi(Target::hkcu(DESK, "TileWallpaper"), sz("0"))]),
            ]),
            "fill",
            Scene::Desktop,
        )
        .refresh(&[R::Wallpaper])
        .kw("fit fill stretch tile center span"),
    );
    v.push(
        opt(
            "desktop.icons",
            C::Desktop,
            "Show desktop icons",
            "Hides or shows every icon on the desktop. The files stay where they are.",
            Kind::Choices(vec![ch("show", "Show", vec![wi(adv("HideIcons"), dw(0))]), ch("hide", "Hide", vec![w(adv("HideIcons"), dw(1))])]),
            "show",
            Scene::Icons,
        )
        .refresh(&[R::Explorer])
        .kw("clean desktop icons"),
    );
    let desk_icon = |clsid: &str, default_shown: bool| -> Vec<Choice> {
        let t = Target::hkcu(DESK_ICONS, clsid);
        vec![
            ch("hide", "Hidden", vec![W { target: t.clone(), val: dw(1), implicit: !default_shown }]),
            ch("show", "Shown", vec![W { target: t, val: dw(0), implicit: default_shown }]),
        ]
    };
    for (id, title, desc, clsid, shown) in [
        ("desktop.thispc", "This PC on the desktop", "An icon that opens This PC: your drives and main folders.", "{20D04FE0-3AEA-1069-A2D8-08002B30309D}", false),
        ("desktop.recycle", "Recycle Bin on the desktop", "The Recycle Bin icon. Deleted files still go to the Recycle Bin when it is hidden.", "{645FF040-5081-101B-9F08-00AA002F954E}", true),
        ("desktop.userfiles", "Your user folder on the desktop", "An icon that opens your own folder with Documents, Pictures and Downloads.", "{59031a47-3f72-44a7-89c5-5595fe6b30ee}", false),
        ("desktop.network", "Network on the desktop", "An icon that shows the PCs and devices on your network.", "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}", false),
        ("desktop.control", "Control Panel on the desktop", "An icon that opens the classic Control Panel.", "{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}", false),
    ] {
        v.push(opt(id, C::Desktop, title, desc, Kind::Choices(desk_icon(clsid, shown)), if shown { "show" } else { "hide" }, Scene::Icons).refresh(&[R::Shell]).kw("desktop icon"));
    }

    // ------------------------------------------------------------ Mouse & cursors
    v.push(
        opt(
            "mouse.scheme",
            C::Mouse,
            "Pointer style",
            "The look of the mouse pointer: white, black, inverted (it takes the opposite colour of what is under it) and larger versions.",
            Kind::Choices(cursor_schemes(sys)),
            "Windows Default",
            Scene::Cursor,
        )
        .refresh(&[R::Cursors])
        .kw("cursor pointer black white inverted scheme"),
    );
    let size = |n: u32| -> Vec<W> {
        let base = 32 + (n - 1) * 16;
        vec![
            W { target: Target::hkcu(r"Software\Microsoft\Accessibility", "CursorSize"), val: dw(n), implicit: n == 1 },
            W { target: Target::hkcu(CURSORS, "CursorBaseSize"), val: dw(base), implicit: n == 1 },
        ]
    };
    v.push(
        opt(
            "mouse.size",
            C::Mouse,
            "Pointer size",
            "Makes the mouse pointer bigger so it is easier to find and follow.",
            Kind::Choices(vec![ch("1", "Normal (1)", size(1)), ch("2", "Larger (2)", size(2)), ch("3", "Large (3)", size(3)), ch("5", "Extra large (5)", size(5)), ch("8", "Huge (8)", size(8))]),
            "1",
            Scene::Cursor,
        )
        .builds(Builds::from(18362))
        .refresh(&[R::Cursors])
        .note("If the pointer keeps its old size, sign out and back in.")
        .kw("cursor big large size accessibility"),
    );
    let speed = |n: u32| vec![w(Target::api(Api::MouseSpeed), dw(n))];
    v.push(
        opt(
            "mouse.speed",
            C::Mouse,
            "Pointer speed",
            "How far the pointer moves when you move the mouse.",
            Kind::Choices(vec![ch("4", "Slow", speed(4)), ch("7", "Slower", speed(7)), ch("10", "Default", speed(10)), ch("13", "Faster", speed(13)), ch("16", "Fast", speed(16))]),
            "10",
            Scene::Mouse,
        )
        .kw("sensitivity speed dpi"),
    );
    v.push(
        opt(
            "mouse.precision",
            C::Mouse,
            "Enhance pointer precision",
            "Moves the pointer further when you move the mouse fast, and less when you move it slowly. Many gamers turn this off.",
            Kind::Choices(api_switch(Api::MouseAccel)),
            "on",
            Scene::Mouse,
        )
        .kw("acceleration gaming"),
    );
    v.push(
        opt(
            "mouse.trails",
            C::Mouse,
            "Pointer trails",
            "Leaves a short trail of pointers behind as it moves, so it is easier to see.",
            Kind::Choices(vec![ch("off", "Off", vec![w(Target::api(Api::MouseTrails), dw(0))]), ch("on", "On", vec![w(Target::api(Api::MouseTrails), dw(7))])]),
            "off",
            Scene::Mouse,
        )
        .kw("trail visibility"),
    );
    v.push(
        opt(
            "mouse.sonar",
            C::Mouse,
            "Show the pointer when you press Ctrl",
            "Press and release Ctrl and a circle shrinks around the pointer, so you can find it.",
            Kind::Choices(api_switch(Api::MouseSonar)),
            "off",
            Scene::Mouse,
        )
        .kw("find pointer ctrl circle sonar"),
    );
    v.push(
        opt(
            "mouse.snap",
            C::Mouse,
            "Jump to the default button",
            "When a dialog box opens, the pointer moves onto its default button (such as OK).",
            Kind::Choices(api_switch(Api::SnapToDefault)),
            "off",
            Scene::Mouse,
        )
        .kw("snap to default button dialog"),
    );
    let lines = |n: u32| vec![w(Target::api(Api::WheelLines), dw(n))];
    v.push(
        opt(
            "mouse.wheel",
            C::Mouse,
            "Lines per wheel step",
            "How far one notch of the mouse wheel scrolls.",
            Kind::Choices(vec![ch("1", "1 line", lines(1)), ch("3", "3 lines", lines(3)), ch("5", "5 lines", lines(5)), ch("10", "10 lines", lines(10)), ch("page", "One screen", lines(u32::MAX))]),
            "3",
            Scene::Wheel,
        )
        .kw("scroll wheel lines"),
    );
    v.push(
        opt(
            "mouse.inactive_scroll",
            C::Mouse,
            "Scroll inactive windows",
            "Scroll the window under the pointer even when another window is in front and active.",
            Kind::Choices(vec![ch("off", "Off", vec![w(Target::hkcu(DESK, "MouseWheelRouting"), dw(0))]), ch("on", "On", vec![wi(Target::hkcu(DESK, "MouseWheelRouting"), dw(2))])]),
            "on",
            Scene::Wheel,
        )
        .builds(Builds::from(10240))
        .refresh(&[R::SignOut])
        .kw("hover scroll background"),
    );

    // ------------------------------------------------------------ Effects & fonts
    v.push(
        opt(
            "fx.animations",
            C::Effects,
            "Animation effects",
            "The small animations Windows and apps play when things open, close and move. Off makes everything appear at once, which some people find calmer.",
            Kind::Choices(api_switch(Api::ClientAreaAnimation)),
            "on",
            Scene::Animation,
        )
        .kw("motion reduce animations accessibility"),
    );
    v.push(
        opt(
            "fx.minmax",
            C::Effects,
            "Animate windows when minimizing and maximizing",
            "Windows shrink into the taskbar and grow back out of it.",
            Kind::Choices(api_switch(Api::MinMaxAnimation)),
            "on",
            Scene::Animation,
        )
        .kw("minimize maximize animation"),
    );
    v.push(
        opt(
            "fx.taskbar_anim",
            C::Effects,
            "Animations in the taskbar",
            "Small animations of taskbar buttons and thumbnails.",
            Kind::Choices(switch(adv("TaskbarAnimations"), 0, 1, true)),
            "on",
            Scene::Taskbar,
        )
        .refresh(&[R::Explorer])
        .kw("taskbar animation"),
    );
    v.push(
        opt(
            "fx.dragfull",
            C::Effects,
            "Show window contents while dragging",
            "When you drag a window you see the whole window move. Off shows only its outline until you let go.",
            Kind::Choices(api_switch(Api::DragFullWindows)),
            "on",
            Scene::Animation,
        )
        .kw("drag outline move"),
    );
    v.push(
        opt(
            "fx.menu",
            C::Effects,
            "Fade or slide menus into view",
            "Menus fade in instead of appearing at once.",
            Kind::Choices(api_switch(Api::MenuAnimation)),
            "on",
            Scene::ContextMenu,
        )
        .kw("menu fade"),
    );
    v.push(
        opt(
            "fx.shadow",
            C::Effects,
            "Shadows under windows",
            "A soft shadow under windows and menus that makes it easier to see which is on top.",
            Kind::Choices(api_switch(Api::DropShadow)),
            "on",
            Scene::Window,
        )
        .kw("shadow depth"),
    );
    v.push(
        opt(
            "fx.cursorshadow",
            C::Effects,
            "Shadow under the mouse pointer",
            "A small shadow under the pointer.",
            Kind::Choices(api_switch(Api::CursorShadow)),
            "on",
            Scene::Cursor,
        )
        .kw("cursor shadow"),
    );
    v.push(
        opt(
            "fx.iconshadow",
            C::Effects,
            "Shadows under icon labels on the desktop",
            "Keeps the names under desktop icons readable on light pictures.",
            Kind::Choices(switch(adv("ListviewShadow"), 0, 1, true)),
            "on",
            Scene::Icons,
        )
        .refresh(&[R::Explorer])
        .kw("desktop label shadow"),
    );
    v.push(
        opt(
            "fx.selrect",
            C::Effects,
            "Translucent selection rectangle",
            "When you drag to select icons, the rectangle is filled with a see-through colour instead of a dotted outline.",
            Kind::Choices(switch(adv("ListviewAlphaSelect"), 0, 1, true)),
            "on",
            Scene::Icons,
        )
        .refresh(&[R::Explorer])
        .kw("selection rectangle marquee"),
    );
    let smoothing = |on: u32, kind: Option<u32>| -> Vec<W> {
        let mut v = vec![w(Target::api(Api::FontSmoothing), dw(on))];
        if let Some(k) = kind {
            v.push(w(Target::api(Api::FontSmoothingType), dw(k)));
        }
        v
    };
    v.push(
        opt(
            "fx.fonts",
            C::Effects,
            "Font smoothing",
            "How the edges of text are drawn. ClearType uses the coloured sub-pixels of your screen for the sharpest text on most monitors; Standard uses grey edges; Off draws hard, pixelated edges.",
            Kind::Choices(vec![ch("cleartype", "ClearType", smoothing(1, Some(2))), ch("standard", "Standard (grey)", smoothing(1, Some(1))), ch("off", "Off", smoothing(0, None))]),
            "cleartype",
            Scene::Text,
        )
        .kw("cleartype antialiasing text sharp blurry fonts"),
    );
    v.push(
        opt(
            "fx.scrollbars",
            C::Effects,
            "Always show scroll bars",
            "Windows hides scroll bars in modern apps until you move the pointer over them. On keeps them visible.",
            Kind::Choices(vec![ch("off", "Off (hide when not in use)", vec![wi(Target::hkcu(r"Control Panel\Accessibility", "DynamicScrollbars"), dw(1))]), ch("on", "On", vec![w(Target::hkcu(r"Control Panel\Accessibility", "DynamicScrollbars"), dw(0))])]),
            "off",
            Scene::Window,
        )
        .builds(Builds::from(17134))
        .refresh(&[R::Theme])
        .note("Apps that are open may keep the old behaviour until you open them again.")
        .kw("scrollbar accessibility"),
    );

    // ------------------------------------------------------------ Lock screen
    v.push(
        opt(
            "lock.picture",
            C::Lock,
            "Lock screen picture",
            "The picture you see before you sign in, with the clock and date.",
            Kind::LockImage,
            "",
            Scene::Lock,
        )
        .note("If the lock screen shows Windows spotlight or a slideshow, this switches it to one picture. Windows keeps its own copy of the file.")
        .kw("lock screen background spotlight picture"),
    );
    v.push(
        opt(
            "lock.facts",
            C::Lock,
            "Fun facts and tips on the lock screen",
            "The text boxes with facts, tips and links that Windows puts on the lock screen picture.",
            Kind::Choices(vec![
                ch("off", "Off", vec![w(Target::hkcu(CDM, "RotatingLockScreenOverlayEnabled"), dw(0)), w(Target::hkcu(CDM, "SubscribedContent-338387Enabled"), dw(0))]),
                ch("on", "On", vec![wi(Target::hkcu(CDM, "RotatingLockScreenOverlayEnabled"), dw(1)), wi(Target::hkcu(CDM, "SubscribedContent-338387Enabled"), dw(1))]),
            ]),
            "on",
            Scene::Lock,
        )
        .kw("facts tips lock spotlight"),
    );
    v.push(
        opt(
            "lock.toasts",
            C::Lock,
            "Notifications on the lock screen",
            "Shows messages and reminders on the lock screen. Off keeps what they say private while the PC is locked.",
            Kind::Choices(switch(Target::hkcu(r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings", "NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK"), 0, 1, true)),
            "on",
            Scene::Lock,
        )
        .kw("notifications toasts privacy"),
    );
    v.push(
        opt(
            "lock.signin_picture",
            C::Lock,
            "Lock screen picture on the sign-in screen",
            "Where you type your PIN or password: show the lock screen picture behind it, or a plain colour.",
            Kind::Choices(policy_switch(Target::reg(Hive::LocalMachine, POLICY_SYSTEM, "DisableLogonBackgroundImage"), "Picture", "Plain colour")),
            "off",
            Scene::SignIn,
        )
        .refresh(&[R::Policy])
        .note("A policy for every account on this PC, so it needs administrator rights.")
        .kw("sign in logon background"),
    );
    v.push(
        opt(
            "lock.acrylic",
            C::Lock,
            "Blurred sign-in screen",
            "Windows blurs the picture behind the PIN or password box. Turn the blur off to see the picture sharp.",
            Kind::Choices(policy_switch(Target::reg(Hive::LocalMachine, POLICY_SYSTEM, "DisableAcrylicBackgroundOnLogon"), "Blurred", "Sharp")),
            "off",
            Scene::SignIn,
        )
        .builds(Builds::from(18362))
        .refresh(&[R::Policy])
        .note("A policy for every account on this PC, so it needs administrator rights.")
        .kw("acrylic blur sign in logon"),
    );

    v.into_iter().map(|b| b.0).collect()
}

/// The pointer schemes Windows ships (HKLM, read only) and the user's own.
/// Each becomes a choice that writes every pointer role, the scheme name and
/// "Scheme Source".
pub fn cursor_schemes(sys: &dyn System) -> Vec<Choice> {
    let mut list: Vec<(String, String, u32)> = Vec::new();
    if let Ok(vals) = sys.values(Hive::LocalMachine, SCHEMES) {
        for (name, v) in vals {
            if let Some(s) = v.as_str() {
                list.push((name, s.to_string(), 2));
            }
        }
    }
    if let Ok(vals) = sys.values(Hive::CurrentUser, &format!(r"{CURSORS}\Schemes")) {
        for (name, v) in vals {
            if let Some(s) = v.as_str() {
                if !list.iter().any(|(n, _, _)| n.eq_ignore_ascii_case(&name)) {
                    list.push((name, s.to_string(), 1));
                }
            }
        }
    }
    if !list.iter().any(|(n, _, _)| n == "Windows Default") {
        // The list in the registry calls the default "Windows Aero".
        let own = default_scheme_paths();
        list.retain(|(_, paths, source)| *source != 2 || !same_paths(paths, &own));
        list.push(("Windows Default".into(), own, 2));
    }
    list.sort_by(|a, b| scheme_rank(&a.0).cmp(&scheme_rank(&b.0)).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    list.into_iter()
        .map(|(name, paths, source)| {
            let parts: Vec<&str> = paths.split(',').collect();
            let mut writes: Vec<W> = CURSOR_ROLES
                .iter()
                .enumerate()
                .map(|(i, role)| {
                    let p = parts.get(i).map(|s| s.trim()).unwrap_or("");
                    W { target: Target::hkcu(CURSORS, role), val: Some(RegValue::ExpandString(p.to_string())), implicit: false }
                })
                .collect();
            writes.push(w(Target::hkcu(CURSORS, ""), sz(&name)));
            writes.push(w(Target::hkcu(CURSORS, "Scheme Source"), dw(source)));
            // The names the Windows mouse settings show for these (the
            // registry has its own, one with a typing mistake).
            let label = match name.as_str() {
                "Windows Aero L" => "Windows Default (large)",
                "Windows Aero XL" | "Windows Aero XL)" => "Windows Default (extra large)",
                n => n,
            };
            ch(&name, label, writes)
        })
        .collect()
}

/// A pointer path in one spelling: Windows writes them with and without
/// `%SystemRoot%`.
fn pointer_path(p: &str) -> String {
    let p = p.trim().trim_matches('"').to_lowercase().replace('/', "\\");
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase();
    p.replace("%systemroot%", &root).replace("%windir%", &root)
}

fn same_paths(a: &str, b: &str) -> bool {
    let part = |s: &str, i: usize| pointer_path(s.split(',').nth(i).unwrap_or(""));
    (0..CURSOR_ROLES.len()).all(|i| part(a, i) == part(b, i))
}

/// Whether the pointer files in use are the ones of this scheme.
pub fn same_pointers(c: &Choice, get: &dyn Fn(&Target) -> Snap) -> bool {
    let path = |v: &Snap| v.as_ref().and_then(|v| v.as_str().map(pointer_path)).unwrap_or_default();
    c.writes.iter().take(CURSOR_ROLES.len()).all(|w| path(&get(&w.target)) == path(&w.val))
}

fn scheme_rank(name: &str) -> u8 {
    if name == "Windows Default" {
        0
    } else if name.starts_with("Windows") {
        1
    } else {
        2
    }
}

/// The paths of the "Windows Default" scheme (Aero pointers).
pub fn default_scheme_paths() -> String {
    let files = [
        "aero_arrow.cur",
        "aero_helpsel.cur",
        "aero_working.ani",
        "aero_busy.ani",
        "",
        "",
        "aero_pen.cur",
        "aero_unavail.cur",
        "aero_ns.cur",
        "aero_ew.cur",
        "aero_nwse.cur",
        "aero_nesw.cur",
        "aero_move.cur",
        "aero_up.cur",
        "aero_link.cur",
        "aero_pin.cur",
        "aero_person.cur",
    ];
    files.iter().map(|f| if f.is_empty() { String::new() } else { format!(r"%SystemRoot%\cursors\{f}") }).collect::<Vec<_>>().join(",")
}

pub fn find<'a>(catalog: &'a [Setting], id: &str) -> Option<&'a Setting> {
    catalog.iter().find(|s| s.id == id)
}
