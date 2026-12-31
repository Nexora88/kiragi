use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::mem::size_of;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{POWERBROADCAST_SETTING, RegisterPowerSettingNotification};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::System::Threading::{CreateEventW, SetEvent};
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NIN_SELECT,
    NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

use crate::audio_level;
use crate::halloween;
use crate::keyboard_wind;
use crate::live_weather;
use crate::log;
use crate::menu::{self, Entry, Icon, Tile};
use crate::new_year;
use crate::prefs::{self, Settings};
use crate::snow::{self, Command, Links};
use crate::store;
use crate::update::{self, Release};
use crate::welcome::{self, Handlers};
use snowhush_core::simulation::Mode;
use snowhush_core::text::{self, tr};
use snowhush_core::wind::{self, Wind};

const CLASS: PCWSTR = w!("SnowhushController");
const WM_TRAY: u32 = WM_APP + 1;
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;
/// Intensity from 0 up in steps of 5%: `ID_SNOWFALL` + the step.
const ID_SNOWFALL: u32 = 100;
const INTENSITY_STEPS: u32 = 21;
/// The system's menu can't hold a slider: its Intensity submenu offers these, in percent.
const INTENSITY_STOPS: [u32; 5] = [0, 25, 50, 75, 100];
const ID_ACCUMULATE: u32 = 200;
const ID_MELT: u32 = 201;
const ID_SCREENSHOTS: u32 = 202;
const ID_LOGIN: u32 = 203;
const ID_WINDOWS: u32 = 204;
const ID_BEHIND: u32 = 205;
const ID_QUIT: u32 = 299;
const ID_UPDATES: u32 = 206;
const ID_CLEAR: u32 = 207;
const ID_HALLOWEEN: u32 = 208;
const ID_NEW_YEAR: u32 = 222;
const ID_TASKBAR: u32 = 209;
const ID_SNOW: u32 = 210;
const ID_AUTUMN: u32 = 211;
const ID_FULL_SCREEN: u32 = 212;
const ID_RAIN: u32 = 213;
const ID_MAX_PERFORMANCE: u32 = 215;
const ID_DEEP: u32 = 216;
const ID_BLOSSOM: u32 = 217;
const ID_SPONSOR: u32 = 218;
const ID_MIXED: u32 = 219;
const ID_GROUND: u32 = 220;
const ID_WALLPAPER: u32 = 223;
const ID_SELECTION: u32 = 224;
const ID_FIGHT_INVITE: u32 = 225;
const ID_FIGHT_JOIN: u32 = 226;
const ID_FIGHT_LEAVE: u32 = 227;
const ID_OPACITY_FOLD: u32 = 221;
const ID_WIND_FOLD: u32 = 228;
const ID_WIND_RANDOM: u32 = 229;
const ID_WIND_RESET: u32 = 230;
const ID_PROFILE_ECO: u32 = 240;
const ID_PROFILE_BALANCED: u32 = 241;
const ID_PROFILE_LIVELY: u32 = 242;
const ID_PROFILE_INTENSE: u32 = 243;
const ID_WIND_CALM: u32 = 244;
const ID_WIND_BREEZE: u32 = 245;
const ID_WIND_POYRAZ: u32 = 246;
const ID_PERF_LOG: u32 = 247;
const ID_MOUSE_BREAK: u32 = 260;
const ID_FOCUS: u32 = 248;
const ID_BREAK_MODE: u32 = 249;
const ID_SMART_PAUSE: u32 = 250;
const TIMER_FOCUS: usize = 4;
const ID_AUDIO_RESPONSE: u32 = 258;
const TIMER_AUDIO_RESPONSE: usize = 10;
const ID_LIVE_WEATHER: u32 = 259;
const ID_SMART_PROFILES: u32 = 262;
const TIMER_APP_PROFILE: usize = 6;
const ID_KEYBOARD_WIND: u32 = 261;
const TIMER_KEYBOARD_WIND: usize = 5;
const ID_SEASON_CALENDAR: u32 = 254;
const ID_GIT_RAIN: u32 = 255;
const ID_EXPORT_PROFILE: u32 = 256;
const ID_IMPORT_PROFILE: u32 = 257;
const TIMER_SEASON: usize = 8;
const TIMER_GIT_RAIN: usize = 9;
/// The system's menu can't hold the wind's pad: its Wind submenu offers `wind::STOPS` from `ID_WIND_STRENGTH` and
/// `wind::ARROWS` from `ID_WIND_WAY`.
const ID_WIND_STRENGTH: u32 = 500;
const ID_WIND_WAY: u32 = 520;
/// The wind as the drawn menu's pad sets it: `ID_WIND` + its strength in steps of 5% times 360 + its direction.
const ID_WIND: u32 = 10_000;
const WIND_IDS: u32 = 21 * 360;
/// Opacity from 10% up in steps of 5%: `ID_OPACITY` + the step.
const ID_OPACITY: u32 = 400;
const OPACITY_STEPS: u32 = 19;
/// The system's menu can't hold a slider: its Opacity submenu offers these, in percent.
const OPACITY_STOPS: [u32; 5] = [100, 80, 60, 40, 20];

const PROJECT_PAGE: &str = "https://github.com/Nexora88/kis-ruhu";
const TIMER_WELCOME: usize = 1;
const TIMER_UPDATES: usize = 2;
const TIMER_HALLOWEEN: usize = 3;
const WM_UPDATE: u32 = WM_APP + 2;
/// The shell's message for a click on the tray notification.
const NIN_BALLOONUSERCLICK: u32 = WM_USER + 5;
const DAY: u32 = 24 * 60 * 60 * 1000;

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
type Checked = std::result::Result<Option<Release>, String>;
/// Finished update checks and whether someone asked for them, waiting for `WM_UPDATE` to pick them up.
static UPDATES: Mutex<Vec<(Checked, bool)>> = Mutex::new(Vec::new());

/// A glyph drawn like the Mac's menu bar ones, at the sizes the tray draws it at.
macro_rules! glyph {
    ($name:literal) => {
        [
            (16, include_bytes!(concat!("../assets/tray/", $name, "-16.png")).as_slice()),
            (20, include_bytes!(concat!("../assets/tray/", $name, "-20.png")).as_slice()),
            (24, include_bytes!(concat!("../assets/tray/", $name, "-24.png")).as_slice()),
            (32, include_bytes!(concat!("../assets/tray/", $name, "-32.png")).as_slice()),
            (40, include_bytes!(concat!("../assets/tray/", $name, "-40.png")).as_slice()),
            (48, include_bytes!(concat!("../assets/tray/", $name, "-48.png")).as_slice()),
            (64, include_bytes!(concat!("../assets/tray/", $name, "-64.png")).as_slice()),
        ]
    };
}

type Glyph = [(i32, &'static [u8]); 7];
const SNOWFLAKE_WHITE: Glyph = glyph!("snowflake-white");
const SNOWFLAKE_BLACK: Glyph = glyph!("snowflake-black");
const LEAF_WHITE: Glyph = glyph!("leaf-white");
const LEAF_BLACK: Glyph = glyph!("leaf-black");
const PUMPKIN_WHITE: Glyph = glyph!("pumpkin-white");
const PUMPKIN_BLACK: Glyph = glyph!("pumpkin-black");
const RAIN_WHITE: Glyph = glyph!("rain-white");
const RAIN_BLACK: Glyph = glyph!("rain-black");
const BLOSSOM_WHITE: Glyph = glyph!("blossom-white");
const BLOSSOM_BLACK: Glyph = glyph!("blossom-black");
const FIR_WHITE: Glyph = glyph!("fir-white");
const FIR_BLACK: Glyph = glyph!("fir-black");

/// What the tray shows: a snowflake, a jack-o'-lantern while it is Halloween and wanted, a fir while it is the New Year
/// and wanted, a leaf while leaves fall, a rain cloud while it rains, or a cherry blossom while its petals fall.
#[derive(Clone, Copy, PartialEq)]
enum Emblem {
    Snowflake,
    Pumpkin,
    Fir,
    Leaf,
    Rain,
    Blossom,
}

impl Emblem {
    fn of(settings: &Settings) -> Emblem {
        if halloween::shows(settings) {
            Emblem::Pumpkin
        } else if new_year::shows(settings) {
            Emblem::Fir
        } else {
            match settings.picked.mode {
                Mode::Snow => Emblem::Snowflake,
                Mode::Autumn => Emblem::Leaf,
                Mode::Rain => Emblem::Rain,
                Mode::Blossom => Emblem::Blossom,
            }
        }
    }

    /// Black on a light taskbar, white on a dark one, as the system's own tray icons.
    fn glyph(self, light: bool) -> &'static Glyph {
        match (self, light) {
            (Emblem::Snowflake, false) => &SNOWFLAKE_WHITE,
            (Emblem::Snowflake, true) => &SNOWFLAKE_BLACK,
            (Emblem::Leaf, false) => &LEAF_WHITE,
            (Emblem::Leaf, true) => &LEAF_BLACK,
            (Emblem::Pumpkin, false) => &PUMPKIN_WHITE,
            (Emblem::Pumpkin, true) => &PUMPKIN_BLACK,
            (Emblem::Fir, false) => &FIR_WHITE,
            (Emblem::Fir, true) => &FIR_BLACK,
            (Emblem::Rain, false) => &RAIN_WHITE,
            (Emblem::Rain, true) => &RAIN_BLACK,
            (Emblem::Blossom, false) => &BLOSSOM_WHITE,
            (Emblem::Blossom, true) => &BLOSSOM_BLACK,
        }
    }
}

/// Whether the taskbar is light: the setting for "your default Windows mode".
fn light_taskbar() -> bool {
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast::<c_void>()),
            Some(&mut size),
        )
    };
    status.is_ok() && value == 1
}

struct App {
    settings: Settings,
    commands: Sender<Command>,
    wake: HANDLE,
    snow: Option<JoinHandle<()>>,
    icon: HICON,
    emblem: Emblem,
    light: bool,
    locked: bool,
    display_off: bool,
    away: bool,
    focus_started: Option<Instant>,
    focus_phase_break: Option<bool>,
    break_mode: bool,
    smart_pause: bool,
    active_profile: Option<snowhush_core::smart::DesktopAppProfile>,
    git_seen_len: u64,
    /// The version the tray last announced.
    update: Option<String>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// Whether Accumulate shows its row of icons, for as long as the app runs.
    static ACCUMULATE_OPEN: Cell<bool> = const { Cell::new(false) };
    /// Whether Opacity shows its slider, for as long as the app runs.
    static OPACITY_OPEN: Cell<bool> = const { Cell::new(false) };
    /// Whether Wind shows its pad, for as long as the app runs.
    static WIND_OPEN: Cell<bool> = const { Cell::new(false) };
}

/// Marks a link to a room handed over in WM_COPYDATA by another copy of Snowhush.
const LINK: usize = 0x534E_4C4B;
/// Command-line settings forwarded to the already-running instance.
const CLI_OPTIONS: usize = 0x534E_434C;

/// Hands a link to a snowball fight to the copy of Snowhush already running. Returns whether it took it.
pub fn hand_over(link: &str) -> bool {
    hand_over_payload(LINK, link)
}

/// Sends CLI options to the running controller, rather than silently exiting on a second launch.
pub fn hand_over_cli(args: &[String]) -> bool {
    if args.is_empty() {
        return true;
    }
    hand_over_payload(CLI_OPTIONS, &args.join("\n"))
}

fn hand_over_payload(kind: usize, payload: &str) -> bool {
    let text: Vec<u16> = payload.encode_utf16().collect();
    unsafe {
        let Ok(window) = FindWindowW(CLASS, PCWSTR::null()) else { return false };
        let data = COPYDATASTRUCT { dwData: kind, cbData: (text.len() * 2) as u32, lpData: text.as_ptr() as *mut c_void };
        let mut result = 0;
        SendMessageTimeoutW(window, WM_COPYDATA, WPARAM(0), LPARAM(&raw const data as isize), SMTO_ABORTIFHUNG, 5000, Some(&mut result)).0 != 0
            && result == 1
    }
}

/// The tray icon and its menu, and the system events that pause the snow, on the main thread;
/// the snow itself runs on its own thread so menus and other modal loops never stall it. `link`, to a snowball fight,
/// is joined once the snow runs.
pub fn run(link: Option<String>, cli_args: Vec<String>) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: instance.into(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&class);
        let window = CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, w!("Kırağı"), WS_OVERLAPPED, 0, 0, 0, 0, None, None, Some(instance.into()), None)?;
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);

        let mut settings = Settings::load();
        if !cli_args.is_empty() {
            match apply_cli_settings(&mut settings, &cli_args) {
                Ok(_) => settings.save(),
                Err(error) => log!("CLI options ignored: {error}"),
            }
        }
        let (commands, receiver) = mpsc::channel();
        keyboard_wind::set_enabled(settings.keyboard_wind);
        let wake = CreateEventW(None, false, false, None)?;
        let links = Links { wake: wake.0 as isize, controller: window.0 as isize };
        if settings.live_weather {
            live_weather::set_enabled(true, commands.clone());
        }
        let snow = thread::Builder::new().name("snow".into()).spawn(move || snow::run(receiver, links, settings)).ok();
        let emblem = Emblem::of(&settings);
        let light = light_taskbar();
        let icon = tray_icon(emblem, light);
        add_tray_icon(window, icon);
        let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
        let _ = RegisterPowerSettingNotification(HANDLE(window.0), &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
        if !settings.welcomed {
            SetTimer(Some(window), TIMER_WELCOME, 1200, None);
        }
        // The Store keeps its own copy up to date.
        if !store::packaged() {
            SetTimer(Some(window), TIMER_UPDATES, 30_000, None);
        }
        SetTimer(Some(window), TIMER_KEYBOARD_WIND, 10_000, None);
        SetTimer(Some(window), TIMER_HALLOWEEN, 60_000, None);
        SetTimer(Some(window), TIMER_SEASON, 60 * 60 * 1000, None);
        SetTimer(Some(window), TIMER_GIT_RAIN, 3_000, None);
        SetTimer(Some(window), TIMER_FOCUS, 1_000, None);
        SetTimer(Some(window), TIMER_APP_PROFILE, 3_000, None);
        let git_seen_len = prefs::git_contributions_path().and_then(|path| std::fs::metadata(path).ok()).map_or(0, |meta| meta.len());
        APP.set(Some(App {
            settings,
            commands,
            wake,
            snow,
            icon,
            emblem,
            light,
            locked: false,
            display_off: false,
            away: false,
            focus_started: None,
            focus_phase_break: None,
            break_mode: false,
            smart_pause: false,
            active_profile: None,
            git_seen_len,
            update: None,
        }));
        audio_level::set_enabled(settings.audio_response);
        if settings.audio_response {
            SetTimer(Some(window), TIMER_AUDIO_RESPONSE, 100, None);
        }
        if let Some(link) = link {
            APP.with_borrow(|app| app.as_ref().map(|app| send(app, Command::FightLink(link))));
        }

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

unsafe extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_TRAY => {
            let event = (lparam.0 & 0xffff) as u32;
            if event == WM_CONTEXTMENU || event == NIN_SELECT || event == NIN_KEYSELECT {
                let x = (wparam.0 & 0xffff) as i16 as i32;
                let y = ((wparam.0 >> 16) & 0xffff) as i16 as i32;
                show_menu(window, x, y);
            } else if event == NIN_BALLOONUSERCLICK && APP.with_borrow(|app| app.as_ref().is_some_and(|app| app.update.is_some())) {
                update::open(update::STORE);
            }
            LRESULT(0)
        }
        WM_WTSSESSION_CHANGE => {
            update(|app| match wparam.0 as u32 {
                WTS_SESSION_LOCK => app.locked = true,
                WTS_SESSION_UNLOCK => app.locked = false,
                WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT => app.away = true,
                WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT => app.away = false,
                _ => {}
            });
            LRESULT(0)
        }
        WM_POWERBROADCAST if wparam.0 as u32 == PBT_POWERSETTINGCHANGE => {
            let setting = unsafe { &*(lparam.0 as *const POWERBROADCAST_SETTING) };
            if setting.PowerSetting == GUID_CONSOLE_DISPLAY_STATE {
                let off = setting.Data[0] == 0;
                update(|app| app.display_off = off);
            }
            LRESULT(1)
        }
        WM_CLOSE => {
            quit(window);
            LRESULT(0)
        }
        WM_COPYDATA => {
            let data = unsafe { &*(lparam.0 as *const COPYDATASTRUCT) };
            if data.lpData.is_null() || data.cbData == 0 || data.cbData % 2 != 0 {
                return LRESULT(0);
            }
            let units = unsafe { std::slice::from_raw_parts(data.lpData as *const u16, data.cbData as usize / 2) };
            let payload = String::from_utf16_lossy(units);
            match data.dwData {
                LINK => {
                    APP.with_borrow(|app| app.as_ref().map(|app| send(app, Command::FightLink(payload))));
                    LRESULT(1)
                }
                CLI_OPTIONS => {
                    let args: Vec<String> = payload.lines().map(str::to_owned).collect();
                    let applied = APP.with_borrow_mut(|app| {
                        let Some(app) = app else { return false };
                        match apply_cli_to_app(app, &args) {
                            Ok(()) => true,
                            Err(error) => {
                                log!("CLI command rejected: {error}");
                                false
                            }
                        }
                    });
                    if applied {
                        refresh_icon(window);
                        LRESULT(1)
                    } else {
                        LRESULT(0)
                    }
                }
                _ => LRESULT(0),
            }
        }
        WM_TIMER if wparam.0 == TIMER_UPDATES => {
            unsafe { SetTimer(Some(window), TIMER_UPDATES, DAY, None) };
            check_for_updates(window, false);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_KEYBOARD_WIND => {
            let count = keyboard_wind::take_count();
            APP.with_borrow(|app| {
                if let Some(app) = app {
                    let percent =
                        if app.settings.keyboard_wind { snowhush_core::smart::typing_wind_percent(count, if count == 0 { 5 } else { 0 }) } else { 0 };
                    send(app, Command::TypingWind(percent));
                }
            });
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_HALLOWEEN => {
            refresh_icon(window);
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_SEASON => {
            APP.with_borrow_mut(|app| {
                let Some(app) = app else {
                    return;
                };
                if !app.settings.seasonal_calendar {
                    return;
                }
                let date = unsafe { GetLocalTime() };
                let Some(season) = snowhush_core::seasons::from_date(date.wMonth as u8, date.wDay as u8) else {
                    return;
                };
                let mode = snowhush_core::seasons::mode(season);
                if app.settings.picked.pick(mode) {
                    switch_modes(app);
                }
            });
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_GIT_RAIN => {
            APP.with_borrow_mut(|app| {
                let Some(app) = app else {
                    return;
                };
                if !app.settings.git_rain {
                    return;
                }
                let Some(path) = prefs::git_contributions_path() else {
                    return;
                };
                let Ok(bytes) = std::fs::read(&path) else {
                    return;
                };
                let end = bytes.len() as u64;
                if end <= app.git_seen_len {
                    return;
                }
                let start = app.git_seen_len.min(end) as usize;
                let events = bytes[start..].iter().filter(|&&byte| byte == b'\n').count().min(8);
                app.git_seen_len = end;
                if events == 0 {
                    return;
                }
                let width = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(1) as f32;
                let height = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(1) as f32;
                let mut pieces = Vec::with_capacity(events * 8);
                for index in 0..events * 8 {
                    let x = (index as f32 * 97.0 + width * 0.23) % width;
                    let y = height * 0.72 + (index % 5) as f32 * 12.0;
                    pieces.push(snow::Piece {
                        x,
                        y,
                        velocity: snowhush_core::geometry::V2::new((index as f32 % 5.0 - 2.0) * 28.0, -55.0 - (index % 4) as f32 * 18.0),
                        color: [0.18, 0.82, 0.42],
                    });
                }
                send(app, Command::Scatter(pieces));
            });
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_FOCUS => {
            let transition = APP.with_borrow_mut(|app| {
                let app = app.as_mut()?;
                let started = app.focus_started?;
                let elapsed = started.elapsed().as_secs() % (30 * 60);
                let is_break = elapsed >= 25 * 60;
                if app.focus_phase_break == Some(is_break) {
                    None
                } else {
                    app.focus_phase_break = Some(is_break);
                    Some(is_break)
                }
            });
            if let Some(is_break) = transition {
                notify(
                    window,
                    if is_break { "Mola zamanı" } else { "Odak zamanı" },
                    if is_break { "25 dakikalık odak tamamlandı. 5 dakika mola ver." } else { "Mola bitti. Yeni odak turu başladı." },
                );
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_APP_PROFILE => {
            let process = crate::tracker::foreground_process_name();
            let detected = snowhush_core::smart::desktop_app_profile(&process);
            APP.with_borrow_mut(|app| {
                let Some(app) = app else {
                    return;
                };
                let next = if app.settings.smart_profiles { detected } else { None };
                if next == app.active_profile {
                    return;
                }
                let (intensity, opacity, extra_wind) =
                    next.map(snowhush_core::smart::desktop_profile_values).unwrap_or((app.settings.intensity as u8, app.settings.opacity as u8, 0));
                send(app, Command::Intensity(intensity as f32 / 100.0));
                send(app, Command::FallingOpacity(opacity as f32 / 100.0));
                let wind = if next.is_some() {
                    Wind::new(app.settings.wind.strength.saturating_add(u32::from(extra_wind)).min(100), app.settings.wind.direction)
                } else {
                    app.settings.wind
                };
                send(app, Command::Wind { wind, random: if next.is_some() { false } else { app.settings.wind_random } });
                app.active_profile = next;
            });
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            refresh_icon(window);
            unsafe { DefWindowProcW(window, message, wparam, lparam) }
        }
        WM_TIMER if wparam.0 == TIMER_AUDIO_RESPONSE => {
            let level = audio_level::level_percent();
            APP.with_borrow(|app| {
                if let Some(app) = app {
                    let percent = if app.settings.audio_response { snowhush_core::smart::audio_wind_percent(level) } else { 0 };
                    send(app, Command::AudioWind(percent));
                }
            });
            LRESULT(0)
        }
        WM_UPDATE => {
            let finished = UPDATES.lock().map(|mut updates| std::mem::take(&mut *updates)).unwrap_or_default();
            for (result, asked) in finished {
                updated(window, result, asked);
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_WELCOME => {
            unsafe {
                let _ = KillTimer(Some(window), TIMER_WELCOME);
            }
            welcome::show(Handlers {
                scatter: Box::new(|pieces| {
                    APP.with_borrow(|app| {
                        if let Some(app) = app {
                            send(app, Command::Scatter(pieces));
                        }
                    })
                }),
                finished: Box::new(|| {
                    APP.with_borrow_mut(|app| {
                        let Some(app) = app else { return };
                        app.settings.welcomed = true;
                        app.settings.save();
                    })
                }),
                skipped: Box::new(|| {
                    APP.with_borrow(|app| {
                        if let Some(app) = app {
                            send(app, Command::ReleaseSnowfall);
                        }
                    })
                }),
            });
            LRESULT(0)
        }
        _ if message != 0 && message == TASKBAR_CREATED.load(Ordering::Relaxed) => {
            APP.with_borrow(|app| {
                if let Some(app) = app {
                    add_tray_icon(window, app.icon);
                    send(app, Command::ShellRestarted);
                }
            });
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// Changes what pauses the snow and tells the snow thread whether it may run.
fn update(change: impl FnOnce(&mut App)) {
    APP.with_borrow_mut(|app| {
        let Some(app) = app else { return };
        change(app);
        let active = !app.locked && !app.display_off && !app.away;
        send(app, Command::Active(active));
    });
}

fn send(app: &App, command: Command) {
    let _ = app.commands.send(command);
    unsafe {
        let _ = SetEvent(app.wake);
    }
}

/// Applies the supported Windows CLI subset to settings. Unsupported seasons fail explicitly.
fn apply_cli_settings(settings: &mut Settings, args: &[String]) -> std::result::Result<(bool, bool), String> {
    if args.len() % 2 != 0 {
        return Err("Her seçenek için bir değer gerekli.".to_string());
    }
    let mut next = *settings;
    let mut season_changed = false;
    let mut wind_changed = false;
    for pair in args.chunks_exact(2) {
        match pair[0].as_str() {
            "--mevsim" | "--season" => {
                let mode = match pair[1].to_lowercase().as_str() {
                    "kis" | "kış" | "winter" => Mode::Snow,
                    "ilkbahar" | "spring" => Mode::Blossom,
                    "sonbahar" | "autumn" => Mode::Autumn,
                    "yaz" | "summer" => return Err("Yaz modu henüz mevcut efekt motorunda bulunmuyor.".to_string()),
                    "otomatik" | "auto" => return Err("Otomatik mevsim seçimi henüz Windows arayüzüne bağlanmadı.".to_string()),
                    value => return Err(format!("Bilinmeyen mevsim: {value}")),
                };
                next.picked.pick(mode);
                season_changed = true;
            }
            "--ruzgar" | "--wind" => {
                next.wind = match pair[1].to_lowercase().as_str() {
                    "sakin" | "calm" => Wind::CALM,
                    "esinti" | "breeze" => Wind::new(20, 45),
                    "poyraz" => Wind::new(45, 45),
                    value => return Err(format!("Bilinmeyen rüzgâr: {value}")),
                };
                next.wind_random = false;
                wind_changed = true;
            }
            flag => return Err(format!("Bilinmeyen seçenek: {flag}")),
        }
    }
    *settings = next;
    Ok((season_changed, wind_changed))
}

/// Applies a validated command to the live renderer and persists the resulting settings.
fn apply_cli_to_app(app: &mut App, args: &[String]) -> std::result::Result<(), String> {
    let (season_changed, wind_changed) = apply_cli_settings(&mut app.settings, args)?;
    app.settings.save();
    if season_changed {
        switch_modes(app);
    }
    if wind_changed {
        send(app, Command::Wind { wind: app.settings.wind, random: false });
    }
    Ok(())
}

fn show_menu(window: HWND, x: i32, y: i32) {
    let current = || APP.with_borrow(|app| app.as_ref().map(|app| app.settings));
    let Some(settings) = current() else { return };
    let mut toggle = |id: u32| {
        choose(window, id, prefs::opens_at_login());
        entries(&current().unwrap_or(settings), prefs::opens_at_login(), true)
    };
    let native = || native_menu(window, x, y, &entries(&settings, prefs::opens_at_login(), false));
    let chosen = if menu::available() {
        menu::track(x, y, entries(&settings, prefs::opens_at_login(), true), light_taskbar(), &mut toggle).unwrap_or_else(|error| {
            log!("menu failed, using the system's: {error}");
            native()
        })
    } else {
        native()
    };
    choose(window, chosen, prefs::opens_at_login());
}

/// What the tray menu lists, with what is on or off: sliders in the drawn menu, submenus in the system's.
fn entries(settings: &Settings, login: bool, sliders: bool) -> Vec<Entry> {
    let picked = settings.picked.modes();
    let falling: Vec<Mode> = Mode::ALL.iter().copied().filter(|mode| picked.contains(mode)).collect();
    // Mixed, the kinds are checkboxes and picking one leaves the menu open for the other; alone, one of a set.
    let kind = |id: u32, label: &str, mode: Mode| {
        if settings.picked.mixed {
            Entry::toggle(id, label, picked.contains(&mode), true)
        } else {
            Entry::choice(id, label, settings.picked.mode == mode)
        }
    };
    let modes = vec![
        Entry::toggle(ID_MIXED, tr("mixed"), settings.picked.mixed, true),
        Entry::Separator,
        kind(ID_SNOW, tr("snow"), Mode::Snow),
        kind(ID_AUTUMN, tr("autumn"), Mode::Autumn),
        kind(ID_RAIN, tr("rain"), Mode::Rain),
        kind(ID_BLOSSOM, tr("blossom"), Mode::Blossom),
        Entry::Separator,
        Entry::item(ID_HALLOWEEN, tr("halloween"), halloween::wanted(settings.halloween), falling == [Mode::Snow]),
        Entry::item(ID_NEW_YEAR, tr("newyear"), new_year::wanted(settings.new_year), falling == [Mode::Snow]),
    ];
    let mut behavior = vec![Entry::header(tr("behavior"))];
    // Rain doesn't lie anywhere: nothing to keep, melt or clear.
    let heaps: Vec<Mode> = falling.iter().copied().filter(|&mode| mode != Mode::Rain).collect();
    if !heaps.is_empty() {
        let melt = tr(if heaps.contains(&Mode::Snow) {
            "melt.snow"
        } else if heaps == [Mode::Blossom] {
            "melt.blossom"
        } else {
            "melt.autumn"
        });
        behavior.push(Entry::toggle(ID_MELT, melt, settings.melt, settings.accumulates()));
    }
    let mut options = behavior;
    options.extend([
        Entry::toggle(ID_DEEP, tr("deep"), settings.depth, true),
        Entry::toggle(ID_MOUSE_BREAK, "Fareyle kar parçala", settings.mouse_breaking, true),
        Entry::Separator,
        Entry::header(tr("display")),
        Entry::toggle(ID_BEHIND, tr("behind"), settings.behind_windows, true),
        Entry::toggle(ID_FULL_SCREEN, tr("full_screen"), settings.over_full_screen, !settings.behind_windows),
        Entry::toggle(ID_TASKBAR, tr("taskbar"), settings.behind_taskbar, true),
        Entry::toggle(ID_LIVE_WEATHER, "Konuma göre canlı hava (Open-Meteo)", settings.live_weather, true),
        Entry::toggle(ID_SCREENSHOTS, tr("screenshots"), settings.show_in_screenshots, true),
        Entry::toggle(ID_AUDIO_RESPONSE, "Sistem sesine tepki", settings.audio_response, true),
        Entry::toggle(ID_MAX_PERFORMANCE, tr("performance"), settings.max_performance, true),
        Entry::toggle(ID_SMART_PROFILES, "Uygulama profilleri (VS Code / tarayıcı / oyun)", settings.smart_profiles, true),
        Entry::item(ID_PERF_LOG, tr("performance.report"), false, true),
        Entry::toggle(ID_KEYBOARD_WIND, "Klavye etkinliğine göre rüzgâr", settings.keyboard_wind, true),
        Entry::Separator,
        Entry::header(tr("general")),
        Entry::toggle(ID_LOGIN, tr("login"), login, true),
        Entry::toggle(ID_SEASON_CALENDAR, "Mevsim takvimiyle otomatik efekt", settings.seasonal_calendar, true),
        Entry::toggle(ID_GIT_RAIN, "Yerel Git katkı yağmuru", settings.git_rain, true),
        Entry::item(ID_EXPORT_PROFILE, "Profili dışa aktar", false, true),
        Entry::item(ID_IMPORT_PROFILE, "Profili içe aktar (profile.json)", false, true),
    ]);
    if !store::packaged() {
        options.push(Entry::item(ID_UPDATES, tr("updates"), false, true));
    }
    let profiles = Entry::Submenu {
        label: tr("profiles").to_string(),
        entries: vec![
            Entry::choice(
                ID_PROFILE_ECO,
                tr("profile.eco"),
                settings.intensity == 20
                    && settings.opacity == 75
                    && settings.wind.strength == 0
                    && !settings.wind_random
                    && !settings.max_performance,
            ),
            Entry::choice(ID_PROFILE_BALANCED, tr("profile.balanced"), settings.intensity == 45),
            Entry::choice(ID_PROFILE_LIVELY, tr("profile.lively"), settings.intensity == 70),
            Entry::choice(ID_PROFILE_INTENSE, tr("profile.intense"), settings.intensity == 100),
        ],
        shimmer: false,
    };
    let mut entries = if sliders {
        vec![
            profiles.clone(),
            Entry::header(tr("intensity")),
            Entry::slider(ID_SNOWFALL, settings.intensity.clamp(0, 100) / 5, INTENSITY_STEPS, &percent(settings.intensity)),
            // Opacity is set once and left, so it folds away like Accumulate, its value on the row.
            Entry::Disclosure {
                id: ID_OPACITY_FOLD,
                label: tr("opacity").to_string(),
                summary: format!("{}%", settings.opacity),
                icons: Vec::new(),
                open: OPACITY_OPEN.get(),
                keeps_summary: true,
            },
            Entry::folded_slider(ID_OPACITY, (settings.opacity.clamp(10, 100) - 10) / 5, OPACITY_STEPS, OPACITY_OPEN.get()),
            Entry::Separator,
        ]
    } else {
        let intensities =
            INTENSITY_STOPS.iter().map(|&stop| Entry::choice(ID_SNOWFALL + stop / 5, &percent(stop), stop == settings.intensity)).collect();
        let opacities =
            OPACITY_STOPS.iter().map(|&stop| Entry::choice(ID_OPACITY + (stop - 10) / 5, &format!("{stop}%"), stop == settings.opacity)).collect();
        vec![
            profiles,
            Entry::Submenu { label: tr("intensity").to_string(), entries: intensities, shimmer: false },
            Entry::Submenu { label: tr("opacity").to_string(), entries: opacities, shimmer: false },
        ]
    };
    // Keep the most-used controls together at the top of the acrylic Kırağı panel.
    entries.insert(0, Entry::Header(tr("control.center").to_string()));
    entries.insert(1, Entry::Separator);
    entries.insert(2, Entry::Header(tr("quick.controls").to_string()));
    entries.insert(3, Entry::Submenu { label: tr("mode").to_string(), entries: modes, shimmer: false });
    entries.extend(winds(settings, sliders));
    entries.push(Entry::header(tr("behavior")));
    entries.push(Entry::item(ID_FOCUS, "Pomodoro başlat / durdur", false, true));
    entries.push(Entry::item(ID_BREAK_MODE, "Tek tıkla Mola modu", false, true));
    entries.push(Entry::item(ID_SMART_PAUSE, "Tam ekranda akıllı duraklatma", false, true));
    entries.push(Entry::Separator);
    entries.extend(accumulate(settings, !heaps.is_empty(), sliders));
    if settings.fights() {
        let (status, hosting, inside) = crate::fight::shown();
        let mut fighting = Vec::new();
        // Out of a room, how to throw.
        let status = status.unwrap_or_else(|| tr("fight.hint.ctrl").to_string());
        fighting.push(Entry::item(0, &status, false, false));
        let invite = tr(if hosting { "fight.copy" } else { "fight.invite" });
        // The drawn menu stays open on these, for what they bring about to show in it; its rows keep their number, as it
        // closes should they change.
        let row = |id: u32, label: &str, enabled: bool| {
            if sliders { Entry::toggle(id, label, false, enabled) } else { Entry::item(id, label, false, enabled) }
        };
        fighting.push(row(ID_FIGHT_INVITE, invite, true));
        fighting.push(row(ID_FIGHT_JOIN, tr("fight.join"), true));
        fighting.push(row(ID_FIGHT_LEAVE, tr("fight.leave"), inside));
        entries.push(Entry::Submenu { label: tr("fight").to_string(), entries: fighting, shimmer: true });
    }
    if !heaps.is_empty() {
        entries.push(Entry::item(ID_CLEAR, text::kinds("clear", &heaps), false, true));
    }
    entries.extend([
        Entry::Separator,
        Entry::Submenu { label: tr("settings").to_string(), entries: options, shimmer: false },
        Entry::loved(ID_SPONSOR, tr("support")),
        Entry::Header(tr("developer").to_string()),
        Entry::item(ID_QUIT, tr("quit"), false, true),
    ]);
    entries
}

/// Where snow settles: a row of icons Accumulate folds out in the drawn menu, a submenu of checkmarks in the system's.
/// Top to bottom, as they lie on the screen. Rain splashes on the ground whatever it says, so with only rain falling
/// there is just the windows.
fn accumulate(settings: &Settings, heaps: bool, drawn: bool) -> Vec<Entry> {
    let mut surfaces = vec![(ID_WINDOWS, Icon::Windows, tr("surface.windows"), settings.snow_on_windows)];
    if heaps {
        surfaces.push((ID_GROUND, Icon::Ground, tr("surface.ground"), settings.ground));
        surfaces.push((ID_WALLPAPER, Icon::Wallpaper, tr("surface.wallpaper"), settings.wallpaper));
    }
    surfaces.push((ID_SELECTION, Icon::Selection, tr("surface.selection"), settings.selection));
    if !drawn {
        let entries = surfaces.iter().map(|&(id, _, label, on)| Entry::item(id, label, on, true)).collect();
        return vec![Entry::Submenu { label: tr("accumulate").to_string(), entries, shimmer: false }];
    }
    let on: Vec<Icon> = surfaces.iter().filter(|surface| surface.3).map(|surface| surface.1).collect();
    // Some on, the row shows their icons rather than their names, which would widen the menu.
    let (summary, icons) = if on.len() == surfaces.len() {
        (tr("all").to_string(), Vec::new())
    } else if on.is_empty() {
        (tr("off").to_string(), Vec::new())
    } else {
        (String::new(), on)
    };
    let open = ACCUMULATE_OPEN.get();
    let tiles = surfaces.into_iter().map(|(id, icon, label, on)| Tile { id, icon, label: label.to_string(), on }).collect();
    vec![
        Entry::Disclosure { id: ID_ACCUMULATE, label: tr("accumulate").to_string(), summary, icons, open, keeps_summary: false },
        Entry::Icons { tiles, shown: open },
    ]
}

/// The wind: a pad Wind folds out in the drawn menu, with buttons for Random and Reset under it, its summary on the row; in the
/// system's, a submenu of its strengths and eight ways, none chosen while it wanders, and choosing one has it blow as set.
fn winds(settings: &Settings, drawn: bool) -> Vec<Entry> {
    let (blowing, random) = (settings.wind, settings.wind_random);
    // Reset can be chosen only while the wind is off its default: calm, set by hand.
    let off_default = random || blowing.strength > 0;
    if drawn {
        let open = WIND_OPEN.get();
        let summary = if random { tr("random").to_string() } else { blowing.summary() };
        return vec![
            Entry::Disclosure { id: ID_WIND_FOLD, label: tr("wind").to_string(), summary, icons: Vec::new(), open, keeps_summary: true },
            Entry::Wind { id: ID_WIND, wind: blowing, wanders: random, shown: open },
            Entry::WindButtons {
                random: ID_WIND_RANDOM,
                label: tr("random").to_string(),
                on: random,
                reset: ID_WIND_RESET,
                can_reset: off_default,
                shown: open,
            },
            Entry::Submenu {
                label: tr("wind.presets").to_string(),
                entries: vec![
                    Entry::choice(ID_WIND_CALM, tr("wind.calm"), !random && blowing.strength == 0),
                    Entry::choice(ID_WIND_BREEZE, tr("wind.breeze"), !random && blowing.strength == 20 && blowing.direction == 45),
                    Entry::choice(ID_WIND_POYRAZ, tr("wind.poyraz"), !random && blowing.strength == 45 && blowing.direction == 45),
                ],
                shimmer: false,
            },
        ];
    }
    let set = !random;
    let blows = set && blowing.strength > 0;
    let mut entries: Vec<Entry> = wind::STOPS
        .iter()
        .zip(ID_WIND_STRENGTH..)
        .map(|(&stop, id)| Entry::choice(id, &if stop == 0 { tr("calm").to_string() } else { format!("{stop}%") }, set && stop == blowing.strength))
        .collect();
    entries.push(Entry::Separator);
    for (k, &arrow) in wind::ARROWS.iter().enumerate() {
        let chosen = blows && blowing.compass() == Some(k);
        entries.push(Entry::Item {
            id: ID_WIND_WAY + k as u32,
            label: arrow.to_string(),
            checked: chosen,
            enabled: blows,
            radio: true,
            keep_open: false,
            heart: false,
        });
    }
    entries.extend([
        Entry::Separator,
        Entry::Submenu {
            label: tr("wind.presets").to_string(),
            entries: vec![
                Entry::choice(ID_WIND_CALM, tr("wind.calm"), !random && blowing.strength == 0),
                Entry::choice(ID_WIND_BREEZE, tr("wind.breeze"), !random && blowing.strength == 20 && blowing.direction == 45),
                Entry::choice(ID_WIND_POYRAZ, tr("wind.poyraz"), !random && blowing.strength == 45 && blowing.direction == 45),
            ],
            shimmer: false,
        },
        Entry::item(ID_WIND_RANDOM, tr("random"), random, true),
        Entry::item(ID_WIND_RESET, tr("reset"), false, off_default),
    ]);
    vec![Entry::Submenu { label: tr("wind").to_string(), entries, shimmer: false }]
}

/// An intensity as its caption: a percentage, or Off.
fn percent(intensity: u32) -> String {
    if intensity == 0 { tr("off").to_string() } else { format!("{intensity}%") }
}

/// The system's own menu, for when the drawn one can't be shown.
fn native_menu(window: HWND, x: i32, y: i32, entries: &[Entry]) -> u32 {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return 0 };
        append(menu, entries);
        // A tray menu only closes on an outside click while its owner is in the foreground.
        let _ = SetForegroundWindow(window);
        let chosen = TrackPopupMenuEx(menu, (TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY).0, x, y, window, None).0 as u32;
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        chosen
    }
}

unsafe fn append(menu: HMENU, entries: &[Entry]) {
    let text = |label: &str| -> Vec<u16> { label.encode_utf16().chain([0]).collect() };
    for entry in entries {
        unsafe {
            match entry {
                Entry::Separator => {
                    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                }
                Entry::Header(label) => {
                    let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, PCWSTR(text(label).as_ptr()));
                }
                Entry::Item { id, label, checked, enabled, radio, .. } => {
                    let flags = MF_STRING | if *checked { MF_CHECKED } else { MF_UNCHECKED } | if *enabled { MF_ENABLED } else { MF_GRAYED };
                    let _ = AppendMenuW(menu, flags, *id as usize, PCWSTR(text(label).as_ptr()));
                    if *radio && *checked {
                        let _ = CheckMenuRadioItem(menu, *id, *id, *id, MF_BYCOMMAND.0);
                    }
                }
                Entry::Submenu { label, entries, .. } => {
                    let Ok(submenu) = CreatePopupMenu() else { continue };
                    append(submenu, entries);
                    let _ = AppendMenuW(menu, MF_POPUP, submenu.0 as usize, PCWSTR(text(label).as_ptr()));
                }
                Entry::Slider { .. } | Entry::Disclosure { .. } | Entry::Icons { .. } | Entry::Wind { .. } | Entry::WindButtons { .. } => {}
            }
        }
    }
}

fn apply_seasonal_calendar(app: &mut App) {
    let date = unsafe { GetLocalTime() };
    let Some(season) = snowhush_core::seasons::from_date(date.wMonth as u8, date.wDay as u8) else {
        return;
    };
    let mode = snowhush_core::seasons::mode(season);
    if app.settings.picked.pick(mode) {
        switch_modes(app);
    }
}

fn choose(window: HWND, chosen: u32, login: bool) {
    match chosen {
        0 => {}
        ID_QUIT => quit(window),
        ID_UPDATES => check_for_updates(window, true),
        ID_SEASON_CALENDAR => APP.with_borrow_mut(|app| {
            if let Some(app) = app {
                app.settings.seasonal_calendar = !app.settings.seasonal_calendar;
                app.settings.save();
                if app.settings.seasonal_calendar {
                    apply_seasonal_calendar(app);
                }
            }
        }),
        ID_GIT_RAIN => APP.with_borrow_mut(|app| {
            if let Some(app) = app {
                app.settings.git_rain = !app.settings.git_rain;
                if let Some(path) = prefs::git_contributions_path() {
                    app.git_seen_len = std::fs::metadata(path).ok().map_or(0, |meta| meta.len());
                }
                app.settings.save();
            }
        }),
        ID_EXPORT_PROFILE => APP.with_borrow(|app| {
            if let Some(app) = app {
                match prefs::export_profile(&app.settings) {
                    Ok(path) => {
                        let _ = std::process::Command::new("explorer.exe").arg(format!("/select,{}", path.display())).spawn();
                    }
                    Err(error) => log!("profile export failed: {error}"),
                }
            }
        }),
        ID_IMPORT_PROFILE => APP.with_borrow_mut(|app| {
            if let Some(app) = app {
                match prefs::import_profile(&mut app.settings) {
                    Ok(_) => {
                        send(app, Command::Intensity(app.settings.intensity as f32 / 100.0));
                        send(app, Command::FallingOpacity(app.settings.opacity as f32 / 100.0));
                        send(app, Command::Wind { wind: app.settings.wind, random: app.settings.wind_random });
                        switch_modes(app);
                    }
                    Err(error) => log!("profile import failed: {error}"),
                }
            }
        }),
        ID_SPONSOR => update::open(PROJECT_PAGE),
        ID_PERF_LOG => {
            if let Some(path) = crate::log::path() {
                let _ = std::process::Command::new("notepad.exe").arg(path).spawn();
            }
        }
        ID_FOCUS => APP.with_borrow_mut(|app| {
            if let Some(app) = app {
                if app.focus_started.is_some() {
                    app.focus_started = None;
                    app.focus_phase_break = None;
                    notify(window, "Pomodoro durduruldu", "Odak zamanlayıcısı durduruldu.");
                } else {
                    app.focus_started = Some(Instant::now());
                    app.focus_phase_break = Some(false);
                    notify(window, "Pomodoro başladı", "25 dakika odak, ardından 5 dakika mola.");
                }
            }
        }),
        ID_BREAK_MODE => APP.with_borrow_mut(|app| {
            if let Some(app) = app {
                app.break_mode = !app.break_mode;
                send(app, Command::Pause(app.break_mode));
                notify(
                    window,
                    if app.break_mode { "Mola modu açık" } else { "Mola modu kapalı" },
                    if app.break_mode { "Masaüstü efektleri duraklatıldı." } else { "Masaüstü efektleri devam ediyor." },
                );
            }
        }),
        ID_SMART_PAUSE => APP.with_borrow_mut(|app| {
            if let Some(app) = app {
                app.smart_pause = !app.smart_pause;
                send(app, Command::SmartPause(app.smart_pause));
                notify(
                    window,
                    if app.smart_pause { "Akıllı duraklatma açık" } else { "Akıllı duraklatma kapalı" },
                    "Windows tam ekran / sunum etkinliği algılandığında efektler duraklatılır.",
                );
            }
        }),
        ID_CLEAR => APP.with_borrow(|app| {
            if let Some(app) = app {
                send(app, Command::ClearSnow(!prefs::animations_enabled()));
            }
        }),
        ID_ACCUMULATE => ACCUMULATE_OPEN.set(!ACCUMULATE_OPEN.get()),
        ID_OPACITY_FOLD => OPACITY_OPEN.set(!OPACITY_OPEN.get()),
        ID_WIND_FOLD => WIND_OPEN.set(!WIND_OPEN.get()),
        ID_PROFILE_ECO | ID_PROFILE_BALANCED | ID_PROFILE_LIVELY | ID_PROFILE_INTENSE => {
            APP.with_borrow_mut(|app| {
                if let Some(app) = app {
                    apply_profile(app, chosen);
                }
            });
        }
        ID_AUDIO_RESPONSE => APP.with_borrow_mut(|app| {
            if let Some(app) = app {
                if app.settings.audio_response {
                    app.settings.audio_response = false;
                    audio_level::set_enabled(false);
                    unsafe { let _ = KillTimer(Some(window), TIMER_AUDIO_RESPONSE); }
                    send(app, Command::AudioWind(0));
                } else {
                    let answer = unsafe { MessageBoxW(Some(window), w!("Kırağı yalnızca varsayılan hoparlör/kulaklık çıkışının anlık ses seviyesini okuyacak. Ses kaydedilmeyecek, saklanmayacak veya gönderilmeyecek. Devam etmek istiyor musun?"), w!("Sistem sesi izni"), MB_YESNO | MB_ICONWARNING) };
                    if answer == IDYES {
                        app.settings.audio_response = true;
                        audio_level::set_enabled(true);
                        unsafe { SetTimer(Some(window), TIMER_AUDIO_RESPONSE, 100, None); }
                    }
                }
                app.settings.save();
            }
        }),
        ID_LOGIN => {
            let status = prefs::set_opens_at_login(!login);
            log!("open at login {}: {status:?}", !login);
        }
        ID_LIVE_WEATHER => APP.with_borrow_mut(|app| {
            if let Some(app) = app {
                if app.settings.live_weather {
                    app.settings.live_weather = false;
                    live_weather::set_enabled(false, app.commands.clone());
                } else if live_weather::request_location_access() {
                    app.settings.live_weather = true;
                    live_weather::set_enabled(true, app.commands.clone());
                } else {
                    log!("location permission was denied; manual mode and wind remain unchanged");
                }
                app.settings.save();
            }
        }),
        ID_HALLOWEEN | ID_NEW_YEAR => {
            APP.with_borrow_mut(|app| {
                let Some(app) = app else { return };
                let settings = &mut app.settings;
                let (today, new_year_today) = (halloween::today(), new_year::today());
                // Turning one holiday on turns the other off.
                if chosen == ID_HALLOWEEN {
                    settings.halloween = settings.halloween.toggled(today);
                    if settings.halloween.wanted(today) {
                        settings.new_year = settings.new_year.turned_off(new_year_today);
                    }
                } else {
                    settings.new_year = settings.new_year.toggled(new_year_today);
                    if settings.new_year.wanted(new_year_today) {
                        settings.halloween = settings.halloween.turned_off(today);
                    }
                }
                settings.save();
                send(app, Command::Holidays { halloween: app.settings.halloween, new_year: app.settings.new_year });
            });
            refresh_icon(window);
        }
        ID_MIXED => {
            APP.with_borrow_mut(|app| {
                let Some(app) = app else { return };
                app.settings.picked.toggle_mixed();
                switch_modes(app);
            });
            refresh_icon(window);
        }
        ID_SNOW | ID_AUTUMN | ID_RAIN | ID_BLOSSOM => {
            let mode = match chosen {
                ID_AUTUMN => Mode::Autumn,
                ID_RAIN => Mode::Rain,
                ID_BLOSSOM => Mode::Blossom,
                _ => Mode::Snow,
            };
            APP.with_borrow_mut(|app| {
                let Some(app) = app else { return };
                if app.settings.picked.pick(mode) {
                    switch_modes(app);
                }
            });
            refresh_icon(window);
        }
        _ => APP.with_borrow_mut(|app| {
            let Some(app) = app else { return };
            let settings = &mut app.settings;
            let command = match chosen {
                ID_GROUND => {
                    settings.ground = !settings.ground;
                    Command::Ground(settings.ground)
                }
                ID_MELT => {
                    settings.melt = !settings.melt;
                    Command::Melt(settings.melt)
                }
                ID_WINDOWS => {
                    settings.snow_on_windows = !settings.snow_on_windows;
                    Command::SnowOnWindows(settings.snow_on_windows)
                }
                ID_BEHIND => {
                    settings.behind_windows = !settings.behind_windows;
                    Command::BehindWindows(settings.behind_windows)
                }
                ID_FULL_SCREEN => {
                    settings.over_full_screen = !settings.over_full_screen;
                    Command::OverFullScreen(settings.over_full_screen)
                }
                ID_TASKBAR => {
                    settings.behind_taskbar = !settings.behind_taskbar;
                    Command::BehindTaskbar(settings.behind_taskbar)
                }
                ID_SCREENSHOTS => {
                    settings.show_in_screenshots = !settings.show_in_screenshots;
                    Command::ShowInScreenshots(settings.show_in_screenshots)
                }
                ID_DEEP => {
                    settings.depth = !settings.depth;
                    Command::Depth(settings.depth)
                }
                ID_WALLPAPER => {
                    settings.wallpaper = !settings.wallpaper;
                    Command::Wallpaper(settings.wallpaper)
                }
                ID_SELECTION => {
                    settings.selection = !settings.selection;
                    Command::Selection(settings.selection)
                }
                ID_MOUSE_BREAK => {
                    settings.mouse_breaking = !settings.mouse_breaking;
                    Command::MouseBreaking(settings.mouse_breaking)
                }
                ID_FIGHT_INVITE => {
                    if crate::fight::shown().1 {
                        crate::fight::notice(tr("fight.copied"));
                    }
                    Command::FightInvite
                }
                ID_FIGHT_JOIN => {
                    if !crate::fight::pasted().is_some_and(|text| snowhush_core::snowman::room::holds_invite(&text)) {
                        crate::fight::notice(tr("fight.nolink"));
                    }
                    Command::FightJoin
                }
                ID_SMART_PROFILES => {
                    settings.smart_profiles = !settings.smart_profiles;
                    Command::Intensity(settings.intensity as f32 / 100.0)
                }
                ID_FIGHT_LEAVE => Command::FightLeave,
                ID_KEYBOARD_WIND => {
                    settings.keyboard_wind = !settings.keyboard_wind;
                    keyboard_wind::set_enabled(settings.keyboard_wind);
                    Command::TypingWind(0)
                }
                ID_MAX_PERFORMANCE => {
                    settings.max_performance = !settings.max_performance;
                    Command::Performance(settings.max_performance)
                }
                id if (ID_OPACITY..ID_OPACITY + OPACITY_STEPS).contains(&id) => {
                    settings.opacity = 10 + 5 * (id - ID_OPACITY);
                    Command::FallingOpacity(settings.opacity as f32 / 100.0)
                }
                id if (ID_SNOWFALL..ID_SNOWFALL + INTENSITY_STEPS).contains(&id) => {
                    settings.intensity = 5 * (id - ID_SNOWFALL);
                    Command::Intensity(settings.intensity as f32 / 100.0)
                }
                ID_WIND_CALM | ID_WIND_BREEZE | ID_WIND_POYRAZ => {
                    settings.wind = match chosen {
                        ID_WIND_BREEZE => Wind::new(20, 45),
                        ID_WIND_POYRAZ => Wind::new(45, 45),
                        _ => Wind::CALM,
                    };
                    settings.wind_random = false;
                    Command::Wind { wind: settings.wind, random: false }
                }
                ID_WIND_RANDOM => {
                    settings.wind_random = !settings.wind_random;
                    Command::Wind { wind: settings.wind, random: settings.wind_random }
                }
                // Set by hand, from the pad or the submenu, the wind no longer wanders.
                ID_WIND_RESET | ID_WIND_STRENGTH.. => {
                    settings.wind = match chosen {
                        ID_WIND_RESET => Wind::CALM,
                        id if (ID_WIND..ID_WIND + WIND_IDS).contains(&id) => Wind::new((id - ID_WIND) / 360 * 5, (id - ID_WIND) % 360),
                        id if (ID_WIND_WAY..ID_WIND_WAY + wind::ARROWS.len() as u32).contains(&id) => {
                            Wind::new(settings.wind.strength, (id - ID_WIND_WAY) * 45)
                        }
                        id => match wind::STOPS.get((id - ID_WIND_STRENGTH) as usize) {
                            Some(&stop) => Wind::new(stop, settings.wind.direction),
                            None => return,
                        },
                    };
                    settings.wind_random = false;
                    Command::Wind { wind: settings.wind, random: false }
                }
                _ => return,
            };
            settings.save();
            send(app, command);
        }),
    }
}

fn apply_profile(app: &mut App, profile: u32) {
    {
        let settings = &mut app.settings;
        match profile {
            ID_PROFILE_ECO => {
                settings.intensity = 20;
                settings.opacity = 75;
                settings.wind = Wind::CALM;
                settings.wind_random = false;
                settings.max_performance = false;
            }
            ID_PROFILE_BALANCED => {
                settings.intensity = 45;
                settings.opacity = 100;
                settings.wind = Wind::CALM;
                settings.wind_random = false;
                settings.max_performance = false;
            }
            ID_PROFILE_LIVELY => {
                settings.intensity = 70;
                settings.opacity = 100;
                settings.wind = Wind::new(20, 45);
                settings.wind_random = false;
                settings.max_performance = false;
            }
            ID_PROFILE_INTENSE => {
                settings.intensity = 100;
                settings.opacity = 100;
                settings.wind = Wind::new(45, 45);
                settings.wind_random = false;
                settings.max_performance = false;
            }
            _ => return,
        }
        settings.save();
    }
    let settings = app.settings;
    send(app, Command::Intensity(settings.intensity as f32 / 100.0));
    send(app, Command::FallingOpacity(settings.opacity as f32 / 100.0));
    send(app, Command::Wind { wind: settings.wind, random: settings.wind_random });
    send(app, Command::Performance(settings.max_performance));
}

fn switch_modes(app: &App) {
    app.settings.save();
    send(app, Command::SwitchMode { picked: app.settings.picked, calm: !prefs::animations_enabled() });
}

/// Checks on another thread and reports back to the window with `WM_UPDATE`.
fn check_for_updates(window: HWND, asked: bool) {
    let target = window.0 as isize;
    thread::spawn(move || {
        let result = update::check();
        if let Ok(mut updates) = UPDATES.lock() {
            updates.push((result, asked));
        }
        unsafe {
            let _ = PostMessageW(Some(HWND(target as _)), WM_UPDATE, WPARAM(0), LPARAM(0));
        }
    });
}

/// A check someone asked for always answers; the daily one only speaks up, once, about a new version.
fn updated(window: HWND, result: std::result::Result<Option<Release>, String>, asked: bool) {
    let current = env!("CARGO_PKG_VERSION");
    match result {
        Ok(Some(release)) if asked => {
            let text = text::fill("update.ask", &[("version", &release.version), ("current", current)]);
            if message(window, &text, MB_YESNO | MB_ICONINFORMATION) == IDYES {
                update::open(update::STORE);
            }
        }
        Ok(Some(release)) => {
            let fresh = APP.with_borrow_mut(|app| {
                let app = app.as_mut()?;
                (app.update.as_deref() != Some(&release.version)).then(|| app.update = Some(release.version.clone()))
            });
            if fresh.is_some() {
                notify(window, &text::fill("update.available", &[("version", &release.version)]), tr("update.click"));
            }
        }
        Ok(None) if asked => {
            message(window, &text::fill("update.latest", &[("current", current)]), MB_OK | MB_ICONINFORMATION);
        }
        Ok(None) => {}
        Err(error) => {
            log!("update check failed: {error}");
            if asked {
                message(window, &format!("{}\n\n{error}", tr("update.failed")), MB_OK | MB_ICONWARNING);
            }
        }
    }
}

fn message(window: HWND, text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe { MessageBoxW(Some(window), PCWSTR(text.as_ptr()), w!("Kırağı"), style | MB_SETFOREGROUND | MB_TOPMOST) }
}

/// A notification from the tray icon.
fn notify(window: HWND, title: &str, text: &str) {
    let title = format!("Kırağı — {title}");
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        uFlags: NIF_INFO,
        dwInfoFlags: NIIF_INFO,
        ..Default::default()
    };
    for (slot, unit) in data.szInfoTitle.iter_mut().zip(title.encode_utf16().take(63)) {
        *slot = unit;
    }
    for (slot, unit) in data.szInfo.iter_mut().zip(text.encode_utf16().take(255)) {
        *slot = unit;
    }
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
}

fn quit(window: HWND) {
    remove_tray_icon(window);
    if let Some(mut app) = APP.with_borrow_mut(Option::take) {
        send(&app, Command::Quit);
        if let Some(snow) = app.snow.take() {
            let _ = snow.join();
        }
        unsafe {
            let _ = DestroyIcon(app.icon);
        }
    }
    unsafe { PostQuitMessage(0) };
}

/// Puts a jack-o'-lantern in the tray while it is Halloween and wanted, a leaf while leaves fall, and the snowflake
/// back after, recoloured whenever the taskbar turns light or dark.
fn refresh_icon(window: HWND) {
    APP.with_borrow_mut(|app| {
        let Some(app) = app else { return };
        let emblem = Emblem::of(&app.settings);
        let light = light_taskbar();
        if emblem == app.emblem && light == app.light {
            return;
        }
        app.emblem = emblem;
        app.light = light;
        let icon = tray_icon(emblem, light);
        let data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            uFlags: NIF_ICON,
            hIcon: icon,
            ..Default::default()
        };
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
            let _ = DestroyIcon(app.icon);
        }
        app.icon = icon;
    });
}

/// The tray's icon at its size for the display's scale, or when its picture can't be had, the app icon from the
/// executable's resources.
fn tray_icon(emblem: Emblem, light: bool) -> HICON {
    unsafe {
        let size = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem());
        if let Some(icon) = picture_icon(emblem.glyph(light), size) {
            return icon;
        }
        let Ok(instance) = GetModuleHandleW(None) else { return HICON::default() };
        LoadImageW(Some(instance.into()), PCWSTR(1 as *const u16), IMAGE_ICON, size, size, LR_DEFAULTCOLOR)
            .map_or(HICON::default(), |icon| HICON(icon.0))
    }
}

/// The picture of `pictures` closest above `size` pixels across, or the largest, as an icon that size.
fn picture_icon(pictures: &[(i32, &[u8])], size: i32) -> Option<HICON> {
    let (_, picture) = pictures.iter().find(|(side, _)| *side >= size).or(pictures.last())?;
    // Icon resources have kept the version Windows 3 gave them; a PNG is taken as one.
    unsafe { CreateIconFromResourceEx(picture, true, 0x0003_0000, size, size, LR_DEFAULTCOLOR) }.ok()
}

fn add_tray_icon(window: HWND, icon: HICON) {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
        uCallbackMessage: WM_TRAY,
        hIcon: icon,
        ..Default::default()
    };
    for (slot, unit) in data.szTip.iter_mut().zip("Kırağı".encode_utf16()) {
        *slot = unit;
    }
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        let _ = Shell_NotifyIconW(NIM_ADD, &data);
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
    }
}

fn remove_tray_icon(window: HWND) {
    let data = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: window, uID: 1, ..Default::default() };
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
    }
}
