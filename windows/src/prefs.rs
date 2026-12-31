use std::ffi::c_void;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW};
use windows::core::{BOOL, PCWSTR, w};

use snowhush_core::halloween::Choice;
use snowhush_core::modes::{self, Picked};
use snowhush_core::simulation::Mode;
use snowhush_core::wind::Wind;

const KEY: PCWSTR = w!("Software\\Snowhush");
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("Snowhush");
const STARTUP_APPROVED: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");

#[derive(Clone, Copy)]
pub struct Settings {
    /// How much falls, in percent: 0 to 100 in steps of 5.
    pub intensity: u32,
    /// Snow and leaves settle along the bottom of the screen.
    pub ground: bool,
    pub melt: bool,
    pub snow_on_windows: bool,
    pub behind_windows: bool,
    /// The snow stays over full-screen apps instead of fading out of their way.
    pub over_full_screen: bool,
    /// The snow settles at the bottom of the screen, under the taskbar, for a taskbar made see-through, as by TranslucentTB.
    pub behind_taskbar: bool,
    pub show_in_screenshots: bool,
    /// The snow also settles on what the desktop draws without a window of its own: a selection dragged across it.
    pub selection: bool,
    /// Break falling snow into a brief scatter where the user clicks; clicks are never blocked.
    pub mouse_breaking: bool,
    /// Snow lies in the wallpaper's picture: Accumulate's Wallpaper.
    pub wallpaper: bool,
    /// Deep Interaction: the snow falls into the wallpaper's depth, behind what is nearer in it.
    pub depth: bool,
    /// How much snow lies in the wallpaper's picture, in thousandths, kept from one run to the next.
    pub picture_level: u32,
    /// Apply the current local-calendar season automatically.
    pub seasonal_calendar: bool,
    /// Watch the local Git hook event file and scatter contribution particles.
    pub git_rain: bool,
    /// Snowballs thrown, counted to three: until then the round tells how to throw.
    pub fight_throws: u32,
    /// Automatically apply local profiles for supported foreground applications.
    pub smart_profiles: bool,
    pub welcomed: bool,
    /// Unix seconds of the first run, or 0 for an install older than the stamp.
    pub installed_at: u32,
    /// Opt-in Windows approximate location and Open-Meteo weather adapter.
    pub live_weather: bool,
    pub halloween: Choice,
    pub new_year: Choice,
    /// Explicitly opted-in system-output peak-level response; never records audio.
    pub audio_response: bool,
    /// What falls: the kind picked last, or two mixed.
    pub picked: Picked,
    /// Drawn at the display's highest rate all the time, instead of only while something is pushed around.
    pub max_performance: bool,
    /// How opaque what falls is drawn, in percent: 10 to 100 in steps of 5.
    pub opacity: u32,
    /// The wind set from the menu, over the breeze.
    pub wind: Wind,
    /// The wind wanders on its own instead of blowing as set.
    pub wind_random: bool,
    /// Count-only keyboard activity wind; no keycodes or text are retained.
    pub keyboard_wind: bool,
}

impl Settings {
    /// Whether snow settles anywhere.
    pub fn accumulates(&self) -> bool {
        self.ground || self.snow_on_windows || self.wallpaper
    }

    /// Whether the wallpaper is read at all: for the snow lying in it, its depth or both.
    pub fn reads_wallpaper(&self) -> bool {
        self.wallpaper || self.depth
    }

    /// Whether snowmen live in the wallpaper's picture for a snowball fight: only with its depth.
    pub fn fights(&self) -> bool {
        self.depth
    }

    pub fn load() -> Settings {
        let calm = !animations_enabled();
        // Before the slider, the intensity was one of Off, Light, Steady, Heavy and Variable.
        let stop = read(w!("snowfall")).map(|i| i.min(4) as usize);
        let welcomed = read(w!("welcomed")).is_some_and(|v| v != 0);
        let installed_at = read(w!("installedAt")).unwrap_or_else(|| {
            let stamp = if welcomed { 0 } else { now() };
            write(w!("installedAt"), stamp);
            stamp
        });
        // Before Accumulate picked where snow settles, it turned settling off everywhere at once.
        let settled = read(w!("accumulate")).is_none_or(|v| v != 0) || read(w!("settleGround")).is_some();
        Settings {
            intensity: read(w!("intensity")).map(|v| v.clamp(0, 100)).or(stop.map(|i| [0, 25, 50, 75, 50][i])).unwrap_or(if calm { 25 } else { 50 }),
            ground: read(w!("settleGround")).map_or(settled, |v| v != 0),
            melt: read(w!("meltSnow")).is_none_or(|v| v != 0),
            snow_on_windows: settled && read(w!("snowOnWindows")).is_none_or(|v| v != 0),
            behind_windows: read(w!("behindWindows")).is_some_and(|v| v != 0),
            over_full_screen: read(w!("showOverFullScreen")).is_some_and(|v| v != 0),
            behind_taskbar: read(w!("behindTaskbar")).is_some_and(|v| v != 0),
            show_in_screenshots: read(w!("showInScreenshots")).is_some_and(|v| v != 0),
            // Before Deep Interaction meant the wallpaper's depth, it meant snow settling on a selection on the desktop.
            selection: read(w!("settleSelection")).or(read(w!("deepInteraction"))).is_some_and(|v| v != 0),
            mouse_breaking: read(w!("mouseBreaking")).is_some_and(|v| v != 0),
            wallpaper: read(w!("settleWallpaper")).is_some_and(|v| v != 0),
            depth: read(w!("wallpaperDepth")).is_none_or(|v| v != 0),
            picture_level: read(w!("pictureLevel")).map_or(0, |v| v.min(2000)),
            seasonal_calendar: read(w!("seasonalCalendar")).is_some_and(|v| v != 0),
            git_rain: read(w!("gitRain")).is_some_and(|v| v != 0),
            fight_throws: read(w!("fightThrows")).map_or(0, |v| v.min(3)),
            smart_profiles: read(w!("smartProfiles")).is_some_and(|v| v != 0),
            welcomed,
            installed_at,
            live_weather: read(w!("liveWeather")).is_some_and(|v| v != 0),
            halloween: Choice { on: read(w!("halloweenOn")).is_some_and(|v| v != 0), skipped: read(w!("halloweenSkipped")).unwrap_or(0) },
            new_year: Choice { on: read(w!("newYearOn")).is_some_and(|v| v != 0), skipped: read(w!("newYearSkipped")).unwrap_or(0) },
            audio_response: read(w!("audioResponse")).is_some_and(|v| v != 0),
            max_performance: read(w!("performance")).is_some_and(|v| v == 1),
            opacity: read(w!("fallingOpacity")).map_or(100, |v| v.clamp(10, 100)),
            wind: Wind::new(read(w!("wind")).unwrap_or(0), read(w!("windDirection")).unwrap_or(Wind::CALM.direction)),
            wind_random: read(w!("windRandom")).is_some_and(|v| v != 0),
            keyboard_wind: read(w!("keyboardWind")).is_some_and(|v| v != 0),
            picked: Picked::load(read(w!("mode")), read(w!("autumn")), read(w!("mixed")), [read(w!("mix0")), read(w!("mix1"))]),
        }
    }

    pub fn save(&self) {
        write(w!("intensity"), self.intensity);
        write(w!("settleGround"), self.ground as u32);
        write(w!("meltSnow"), self.melt as u32);
        write(w!("snowOnWindows"), self.snow_on_windows as u32);
        write(w!("behindWindows"), self.behind_windows as u32);
        write(w!("showOverFullScreen"), self.over_full_screen as u32);
        write(w!("behindTaskbar"), self.behind_taskbar as u32);
        write(w!("showInScreenshots"), self.show_in_screenshots as u32);
        write(w!("settleSelection"), self.selection as u32);
        write(w!("mouseBreaking"), self.mouse_breaking as u32);
        write(w!("settleWallpaper"), self.wallpaper as u32);
        write(w!("wallpaperDepth"), self.depth as u32);
        write(w!("pictureLevel"), self.picture_level);
        write(w!("seasonalCalendar"), self.seasonal_calendar as u32);
        write(w!("gitRain"), self.git_rain as u32);
        write(w!("welcomed"), self.welcomed as u32);
        write(w!("liveWeather"), self.live_weather as u32);
        write(w!("installedAt"), self.installed_at);
        write(w!("smartProfiles"), self.smart_profiles as u32);
        write(w!("halloweenOn"), self.halloween.on as u32);
        write(w!("halloweenSkipped"), self.halloween.skipped);
        write(w!("newYearOn"), self.new_year.on as u32);
        write(w!("newYearSkipped"), self.new_year.skipped);
        write(w!("audioResponse"), self.audio_response as u32);
        write(w!("mode"), modes::number(self.picked.mode));
        write(w!("mixed"), self.picked.mixed as u32);
        write(w!("mix0"), modes::number(self.picked.mix[0]));
        write(w!("mix1"), modes::number(self.picked.mix[1]));
        write(w!("autumn"), (self.picked.mode == Mode::Autumn) as u32);
        write(w!("performance"), self.max_performance as u32);
        write(w!("fallingOpacity"), self.opacity);
        write(w!("wind"), self.wind.strength);
        write(w!("windDirection"), self.wind.direction);
        write(w!("windRandom"), self.wind_random as u32);
        write(w!("keyboardWind"), self.keyboard_wind as u32);
    }
}

/// Keeps the snowballs thrown on their own: the menu's copy of the settings, saved whole, never hears of them.
pub fn keep_fight_throws(count: u32) {
    write(w!("fightThrows"), count);
}

pub fn opens_at_login() -> bool {
    if crate::store::packaged() {
        return crate::store::opens_at_login();
    }
    let mut buffer = [0u16; 1024];
    let mut size = (buffer.len() * 2) as u32;
    let status =
        unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, RUN_VALUE, RRF_RT_REG_SZ, None, Some(buffer.as_mut_ptr().cast::<c_void>()), Some(&mut size)) };
    if status != ERROR_SUCCESS {
        return false;
    }
    let length = buffer.iter().position(|&c| c == 0).unwrap_or(0);
    command().is_some_and(|command| command[..command.len() - 1] == buffer[..length]) && !startup_disabled()
}

/// Whether the system's startup list has Snowhush switched off: its record's first byte is odd then.
fn startup_disabled() -> bool {
    let mut record = [0u8; 64];
    let mut size = record.len() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            STARTUP_APPROVED,
            RUN_VALUE,
            RRF_RT_REG_BINARY,
            None,
            Some(record.as_mut_ptr().cast::<c_void>()),
            Some(&mut size),
        )
    };
    status == ERROR_SUCCESS && size > 0 && record[0] & 1 == 1
}

pub fn set_opens_at_login(on: bool) -> WIN32_ERROR {
    if crate::store::packaged() {
        return crate::store::set_opens_at_login(on);
    }
    unsafe {
        if !on {
            return RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, RUN_VALUE);
        }
        let Some(command) = command() else { return WIN32_ERROR(1) };
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, STARTUP_APPROVED, RUN_VALUE);
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN, RUN_VALUE, REG_SZ.0, Some(command.as_ptr().cast()), (command.len() * 2) as u32)
    }
}

/// The quoted path of this executable, NUL-terminated.
fn command() -> Option<Vec<u16>> {
    let path = std::env::current_exe().ok()?;
    Some(format!("\"{}\"", path.display()).encode_utf16().chain([0]).collect())
}

fn read(name: PCWSTR) -> Option<u32> {
    let mut value = 0u32;
    let mut size = 4u32;
    let status =
        unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, name, RRF_RT_REG_DWORD, None, Some((&raw mut value).cast::<c_void>()), Some(&mut size)) };
    (status == ERROR_SUCCESS).then_some(value)
}

fn now() -> u32 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as u32)
}

fn write(name: PCWSTR, value: u32) {
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, KEY, name, REG_DWORD.0, Some((&raw const value).cast::<c_void>()), 4);
    }
}

/// The "Animation effects" setting: off means the person prefers less motion.
pub fn animations_enabled() -> bool {
    let mut enabled = BOOL(1);
    let result = unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut enabled).cast::<c_void>()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0))
    };
    result.is_err() || enabled.as_bool()
}

/// Local Kırağı data directory shared with the optional repository-local Git hook.
pub fn local_data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).map(|path| path.join("Kiragi"))
}

pub fn git_contributions_path() -> Option<PathBuf> {
    local_data_dir().map(|path| path.join("git-contributions.log"))
}

fn profile_file_path() -> Option<PathBuf> {
    local_data_dir().map(|path| path.join("profile.json"))
}

/// Export a versioned, portable subset of user settings. No machine paths or identifiers are included.
pub fn export_profile(settings: &Settings) -> std::result::Result<PathBuf, String> {
    let path = profile_file_path().ok_or_else(|| "LOCALAPPDATA bulunamadı".to_string())?;
    let folder = path.parent().ok_or_else(|| "Profil klasörü belirlenemedi".to_string())?;
    std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let payload = serde_json::json!({
        "schema": 1,
        "intensity": settings.intensity,
        "opacity": settings.opacity,
        "wind_strength": settings.wind.strength,
        "wind_direction": settings.wind.direction,
        "wind_random": settings.wind_random,
        "mode": modes::number(settings.picked.mode),
        "mixed": settings.picked.mixed,
        "mix": [modes::number(settings.picked.mix[0]), modes::number(settings.picked.mix[1])],
        "ground": settings.ground,
        "melt": settings.melt,
        "snow_on_windows": settings.snow_on_windows,
        "behind_windows": settings.behind_windows,
        "over_full_screen": settings.over_full_screen,
        "behind_taskbar": settings.behind_taskbar,
        "selection": settings.selection,
        "wallpaper": settings.wallpaper,
        "depth": settings.depth
    });
    let bytes = serde_json::to_vec_pretty(&payload).map_err(|error| error.to_string())?;
    std::fs::write(&path, bytes).map_err(|error| error.to_string())?;
    Ok(path)
}

/// Import a validated schema-1 profile atomically; invalid fields leave current settings untouched.
pub fn import_profile(settings: &mut Settings) -> std::result::Result<PathBuf, String> {
    let path = profile_file_path().ok_or_else(|| "LOCALAPPDATA bulunamadı".to_string())?;
    let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if value.get("schema").and_then(|v| v.as_u64()) != Some(1) {
        return Err("Desteklenmeyen profil şeması".to_string());
    }
    let number = |key: &str, min: u64, max: u64| -> std::result::Result<u32, String> {
        let value = value.get(key).and_then(|v| v.as_u64()).ok_or_else(|| format!("{key} sayısal olmalı"))?;
        if value < min || value > max {
            return Err(format!("{key} aralık dışında"));
        }
        Ok(value as u32)
    };
    let boolean = |key: &str| -> std::result::Result<bool, String> {
        value.get(key).and_then(|v| v.as_bool()).ok_or_else(|| format!("{key} mantıksal olmalı"))
    };
    let mode_number = number("mode", 0, 3)?;
    let mode = modes::kind(mode_number).ok_or_else(|| "Bilinmeyen efekt modu".to_string())?;
    let mix = value.get("mix").and_then(|v| v.as_array()).ok_or_else(|| "mix iki mod içermeli".to_string())?;
    if mix.len() != 2 {
        return Err("mix iki mod içermeli".to_string());
    }
    let mix0 = mix[0].as_u64().and_then(|n| modes::kind(n as u32)).ok_or_else(|| "mix[0] geçersiz".to_string())?;
    let mix1 = mix[1].as_u64().and_then(|n| modes::kind(n as u32)).ok_or_else(|| "mix[1] geçersiz".to_string())?;
    if mix0 == mix1 {
        return Err("Karışık modlar farklı olmalı".to_string());
    }
    let mut next = *settings;
    next.intensity = number("intensity", 0, 100)?;
    next.opacity = number("opacity", 10, 100)?;
    next.wind = Wind::new(number("wind_strength", 0, 100)?, number("wind_direction", 0, 359)?);
    next.wind_random = boolean("wind_random")?;
    next.picked = Picked { mode, mixed: boolean("mixed")?, mix: [mix0, mix1] };
    next.ground = boolean("ground")?;
    next.melt = boolean("melt")?;
    next.snow_on_windows = boolean("snow_on_windows")?;
    next.behind_windows = boolean("behind_windows")?;
    next.over_full_screen = boolean("over_full_screen")?;
    next.behind_taskbar = boolean("behind_taskbar")?;
    next.selection = boolean("selection")?;
    next.wallpaper = boolean("wallpaper")?;
    next.depth = boolean("depth")?;
    *settings = next;
    settings.save();
    Ok(path)
}
