//! The light/dark schedule: times, which mode is due now, and the Task
//! Scheduler task (XML) that switches it.
//!
//! The task belongs to the current user, runs only while they are signed in,
//! needs no administrator rights and runs `TintForge.exe --auto-theme HH:MM HH:MM`.
//! It has a daily trigger at each time and a logon trigger, and "run as soon
//! as possible after a missed start", so a PC that was off still catches up.

/// Minutes after midnight.
pub type Hm = u32;

pub const TASK_NAME: &str = r"\TintForge\Light and dark schedule";

pub fn parse_hm(s: &str) -> Option<Hm> {
    let (h, m) = s.trim().split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub fn hm(v: Hm) -> String {
    format!("{:02}:{:02}", v / 60 % 24, v % 60)
}

/// "07:00-19:00" -> (light from, dark from).
pub fn parse(key: &str) -> Option<(Hm, Hm)> {
    let (l, d) = key.split_once('-')?;
    Some((parse_hm(l)?, parse_hm(d)?))
}

pub fn key(light: Hm, dark: Hm) -> String {
    format!("{}-{}", hm(light), hm(dark))
}

/// Whether light mode is due at `now`. Works when dark starts before light
/// (a night-shift schedule) as well.
pub fn light_now(light: Hm, dark: Hm, now: Hm) -> bool {
    if light < dark {
        now >= light && now < dark
    } else {
        now >= light || now < dark
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The task definition. `user` is DOMAIN\name of the current user.
pub fn task_xml(exe: &str, user: &str, light: Hm, dark: Hm) -> String {
    let trig = |t: Hm| format!("    <CalendarTrigger>\n      <StartBoundary>2026-01-01T{}:00</StartBoundary>\n      <Enabled>true</Enabled>\n      <ScheduleByDay><DaysInterval>1</DaysInterval></ScheduleByDay>\n    </CalendarTrigger>\n", hm(t));
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>TintForge</Author>
    <Description>Switches app and Windows colour mode between light and dark. Made by TintForge; turn it off in TintForge (Theme &amp; colours) or delete this task.</Description>
  </RegistrationInfo>
  <Triggers>
{light}{dark}    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <ExecutionTimeLimit>PT1M</ExecutionTimeLimit>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>"{exe}"</Command>
      <Arguments>--auto-theme {l} {d}</Arguments>
    </Exec>
  </Actions>
</Task>
"#,
        light = trig(light),
        dark = trig(dark),
        user = xml_escape(user),
        exe = xml_escape(exe),
        l = hm(light),
        d = hm(dark),
    )
}

/// Reads the times back from a task definition (as `schtasks /query /xml` prints it).
pub fn times_from_xml(xml: &str) -> Option<(Hm, Hm)> {
    let start = xml.find("<Arguments>")? + "<Arguments>".len();
    let end = xml[start..].find("</Arguments>")? + start;
    let args: Vec<&str> = xml[start..end].split_whitespace().collect();
    let i = args.iter().position(|a| *a == "--auto-theme")?;
    Some((parse_hm(args.get(i + 1)?)?, parse_hm(args.get(i + 2)?)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_and_due_mode() {
        assert_eq!(parse("07:00-19:30"), Some((420, 1170)));
        assert_eq!(key(420, 1170), "07:00-19:30");
        assert!(parse("7-19").is_none() && parse("25:00-01:00").is_none() && parse("off").is_none());
        assert!(light_now(420, 1170, 600));
        assert!(!light_now(420, 1170, 1200));
        assert!(!light_now(420, 1170, 60));
        // Night shift: light from 20:00, dark from 08:00.
        assert!(light_now(1200, 480, 1300));
        assert!(light_now(1200, 480, 100));
        assert!(!light_now(1200, 480, 600));
    }

    #[test]
    fn task_xml_round_trip() {
        let x = task_xml(r"C:\Apps\Tint & Co\TintForge.exe", r"PC\someone", 420, 1170);
        assert!(x.contains("<StartBoundary>2026-01-01T07:00:00</StartBoundary>"));
        assert!(x.contains("<StartBoundary>2026-01-01T19:30:00</StartBoundary>"));
        assert!(x.contains("Tint &amp; Co"));
        assert!(x.contains("<StartWhenAvailable>true</StartWhenAvailable>"));
        assert!(x.contains("LeastPrivilege"));
        assert_eq!(times_from_xml(&x), Some((420, 1170)));
        assert_eq!(times_from_xml("<Task></Task>"), None);
    }
}
