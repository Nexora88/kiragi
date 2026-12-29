//! Platform-independent policy for optional productivity and desktop micro-experiences.
//!
//! This module intentionally performs no OS polling, input capture, audio capture, networking, or rendering.
//! Platform adapters must request permission where needed and feed small, privacy-preserving signals here.

/// A Pomodoro phase derived from monotonic elapsed seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusPhase {
    Work,
    Break,
}

/// Returns the current Pomodoro phase and seconds remaining. Zero-length intervals are rejected.
pub fn pomodoro_phase(elapsed_seconds: u64, work_minutes: u16, break_minutes: u16) -> Option<(FocusPhase, u64)> {
    if work_minutes == 0 || break_minutes == 0 {
        return None;
    }
    let work = u64::from(work_minutes) * 60;
    let rest = u64::from(break_minutes) * 60;
    let cycle = work + rest;
    let within = elapsed_seconds % cycle;
    if within < work { Some((FocusPhase::Work, work - within)) } else { Some((FocusPhase::Break, cycle - within)) }
}

/// Whether the overlay should pause because the user is in a high-focus full-screen activity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Activity {
    pub full_screen: bool,
    pub video_playback: bool,
    pub meeting: bool,
}

pub fn should_smart_pause(activity: Activity, enabled: bool) -> bool {
    enabled && (activity.full_screen || activity.video_playback || activity.meeting)
}

/// Fireflies are eligible after 20:00 local time or when Windows reports dark mode.
pub fn fireflies_enabled(local_hour: u8, windows_dark_mode: bool) -> bool {
    local_hour >= 20 || windows_dark_mode
}

/// Converts a microphone peak meter percentage to a bounded wind contribution.
/// The platform adapter supplies only the instantaneous level, never audio samples.
pub fn audio_wind_percent(level_percent: u8) -> u8 {
    ((u16::from(level_percent.min(100)) * 15) / 100) as u8
}

/// A bounded wind suggestion based only on event counts supplied by a platform adapter.
pub fn typing_wind_percent(keys_in_last_10_seconds: u16, quiet_seconds: u64) -> u8 {
    if quiet_seconds >= 5 {
        return 0;
    }
    let activity = (u32::from(keys_in_last_10_seconds) * 2).min(25);
    let fade = (quiet_seconds as u32).min(4);
    activity.saturating_sub(fade * 5) as u8
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialDay {
    None,
    April23Balloons,
    May19RedWhite,
    October29RedWhite,
}

/// Resolve a Turkish national/children's day using the user's local calendar date.
pub fn special_day(month: u8, day: u8) -> SpecialDay {
    match (month, day) {
        (4, 23) => SpecialDay::April23Balloons,
        (5, 19) => SpecialDay::May19RedWhite,
        (10, 29) => SpecialDay::October29RedWhite,
        _ => SpecialDay::None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeasonArg {
    Winter,
    Spring,
    Summer,
    Autumn,
    Automatic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindArg {
    Calm,
    Breeze,
    Poyraz,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CliOptions {
    pub season: Option<SeasonArg>,
    pub wind: Option<WindArg>,
}

/// Parse the small, documented CLI surface. Unknown flags and values fail closed with a useful error.
pub fn parse_cli<I, S>(args: I) -> Result<CliOptions, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut args = args.into_iter();
    let mut options = CliOptions::default();
    while let Some(flag) = args.next() {
        let flag = flag.as_ref();
        let value = args.next().ok_or_else(|| format!("'{flag}' için değer gerekli"))?;
        let value = value.as_ref();
        match flag {
            "--mevsim" | "--season" => {
                options.season = Some(match value {
                    "kis" | "kış" | "winter" => SeasonArg::Winter,
                    "ilkbahar" | "spring" => SeasonArg::Spring,
                    "yaz" | "summer" => SeasonArg::Summer,
                    "sonbahar" | "autumn" => SeasonArg::Autumn,
                    "otomatik" | "auto" => SeasonArg::Automatic,
                    _ => return Err(format!("Bilinmeyen mevsim: {value}")),
                });
            }
            "--ruzgar" | "--wind" => {
                options.wind = Some(match value {
                    "sakin" | "calm" => WindArg::Calm,
                    "esinti" | "breeze" => WindArg::Breeze,
                    "poyraz" => WindArg::Poyraz,
                    _ => return Err(format!("Bilinmeyen rüzgâr: {value}")),
                });
            }
            _ => return Err(format!("Bilinmeyen seçenek: {flag}")),
        }
    }
    Ok(options)
}

/// A foreground-application class for optional, local-only desktop profiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesktopAppProfile {
    Editor,
    Browser,
    Game,
}

/// Classifies executable basenames only; no window titles or document contents are inspected.
pub fn desktop_app_profile(executable: &str) -> Option<DesktopAppProfile> {
    let name = executable.rsplit(['\\', '/']).next().unwrap_or(executable).to_ascii_lowercase();
    match name.as_str() {
        "code.exe" | "code-insiders.exe" | "devenv.exe" | "rider64.exe" | "idea64.exe" | "pycharm64.exe" | "studio64.exe" => {
            Some(DesktopAppProfile::Editor)
        }
        "msedge.exe" | "chrome.exe" | "firefox.exe" | "brave.exe" | "opera.exe" | "vivaldi.exe" => Some(DesktopAppProfile::Browser),
        "cs2.exe"
        | "valorant-win64-shipping.exe"
        | "r5apex.exe"
        | "fortniteclient-win64-shipping.exe"
        | "rocketleague.exe"
        | "gta5.exe"
        | "eldenring.exe"
        | "cyberpunk2077.exe"
        | "witcher3.exe"
        | "minecraft.exe"
        | "javaw.exe" => Some(DesktopAppProfile::Game),
        _ => None,
    }
}

/// (snow intensity, falling opacity, extra wind), all bounded percentages.
pub fn desktop_profile_values(profile: DesktopAppProfile) -> (u8, u8, u8) {
    match profile {
        DesktopAppProfile::Editor => (25, 70, 0),
        DesktopAppProfile::Browser => (40, 85, 8),
        DesktopAppProfile::Game => (0, 100, 0),
    }
}

#[cfg(test)]
mod desktop_profile_tests {
    use super::*;
    #[test]
    fn recognizes_supported_process_basenames_without_titles() {
        assert_eq!(desktop_app_profile(r"C:\\Program Files\\Microsoft VS Code\\Code.exe"), Some(DesktopAppProfile::Editor));
        assert_eq!(desktop_app_profile("msedge.exe"), Some(DesktopAppProfile::Browser));
        assert_eq!(desktop_app_profile("cs2.exe"), Some(DesktopAppProfile::Game));
        assert_eq!(desktop_app_profile("unknown.exe"), None);
    }
    #[test]
    fn profile_values_are_bounded_and_game_overlay_is_quiet() {
        for profile in [DesktopAppProfile::Editor, DesktopAppProfile::Browser, DesktopAppProfile::Game] {
            let (intensity, opacity, wind) = desktop_profile_values(profile);
            assert!(intensity <= 100 && opacity <= 100 && wind <= 25);
        }
        assert_eq!(desktop_profile_values(DesktopAppProfile::Game).0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pomodoro_alternates_work_and_break_without_drift() {
        assert_eq!(pomodoro_phase(0, 25, 5), Some((FocusPhase::Work, 1500)));
        assert_eq!(pomodoro_phase(1499, 25, 5), Some((FocusPhase::Work, 1)));
        assert_eq!(pomodoro_phase(1500, 25, 5), Some((FocusPhase::Break, 300)));
        assert_eq!(pomodoro_phase(1800, 25, 5), Some((FocusPhase::Work, 1500)));
        assert_eq!(pomodoro_phase(10, 0, 5), None);
    }

    #[test]
    fn smart_pause_is_opt_in_and_covers_fullscreen_video_and_meetings() {
        assert!(!should_smart_pause(Activity { full_screen: true, ..Activity::default() }, false));
        assert!(should_smart_pause(Activity { meeting: true, ..Activity::default() }, true));
        assert!(should_smart_pause(Activity { video_playback: true, ..Activity::default() }, true));
    }

    #[test]
    fn fireflies_follow_local_evening_or_dark_mode() {
        assert!(!fireflies_enabled(19, false));
        assert!(fireflies_enabled(20, false));
        assert!(fireflies_enabled(12, true));
    }

    #[test]
    fn audio_wind_is_bounded_and_scales_peak_level() {
        assert_eq!(audio_wind_percent(0), 0);
        assert_eq!(audio_wind_percent(50), 7);
        assert_eq!(audio_wind_percent(100), 15);
        assert_eq!(audio_wind_percent(255), 15);
    }

    #[test]
    fn typing_wind_is_bounded_and_quiets_quickly() {
        assert_eq!(typing_wind_percent(100, 0), 25);
        assert_eq!(typing_wind_percent(100, 1), 20);
        assert_eq!(typing_wind_percent(100, 5), 0);
    }

    #[test]
    fn special_days_are_exact_local_calendar_dates() {
        assert_eq!(special_day(4, 23), SpecialDay::April23Balloons);
        assert_eq!(special_day(5, 19), SpecialDay::May19RedWhite);
        assert_eq!(special_day(10, 29), SpecialDay::October29RedWhite);
        assert_eq!(special_day(10, 30), SpecialDay::None);
    }

    #[test]
    fn cli_accepts_turkish_and_english_aliases() {
        assert_eq!(
            parse_cli(["--mevsim", "kis", "--ruzgar", "poyraz"]),
            Ok(CliOptions { season: Some(SeasonArg::Winter), wind: Some(WindArg::Poyraz) })
        );
        assert!(parse_cli(["--wind", "hurricane"]).is_err());
        assert!(parse_cli(["--mevsim"]).is_err());
    }
}
