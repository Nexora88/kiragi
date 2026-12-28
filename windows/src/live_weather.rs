//! User-consented Windows approximate location and Open-Meteo adapter.
//! Coordinates are rounded to roughly kilometre precision, used in memory only, and never logged or persisted.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator};
use windows::Win32::Networking::WinHttp::IWinHttpRequest;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CLSIDFromProgID, CoCreateInstance};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RO_INIT_SINGLETHREADED, RoInitialize, RoUninitialize};
use windows::core::{BSTR, w};

use crate::log;
use crate::snow::Command;
use snowhush_core::weather::{self, Effect, Observation};

static ENABLED: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);

/// Must be called from the foreground UI thread in response to an explicit user action.
pub fn request_location_access() -> bool {
    unsafe {
        if RoInitialize(RO_INIT_SINGLETHREADED).is_err() {
            return false;
        }
        let allowed =
            Geolocator::RequestAccessAsync().and_then(|operation| operation.join()).is_ok_and(|status| status == GeolocationAccessStatus::Allowed);
        RoUninitialize();
        allowed
    }
}

pub fn set_enabled(on: bool, sender: Sender<Command>) {
    ENABLED.store(on, Ordering::Relaxed);
    if !on {
        let _ = sender.send(Command::Weather(None));
        return;
    }
    if RUNNING.swap(true, Ordering::Relaxed) {
        return;
    }
    if std::thread::Builder::new().name("open-meteo-weather".into()).spawn(move || run(sender)).is_err() {
        RUNNING.store(false, Ordering::Relaxed);
        ENABLED.store(false, Ordering::Relaxed);
        log!("Open-Meteo weather worker could not start");
    }
}

fn run(sender: Sender<Command>) {
    let initialized = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok();
    if !initialized {
        let _ = sender.send(Command::Weather(None));
        ENABLED.store(false, Ordering::Relaxed);
        RUNNING.store(false, Ordering::Relaxed);
        return;
    }
    while ENABLED.load(Ordering::Relaxed) {
        let effect = fetch_effect().ok().flatten();
        if let Err(error) = sender.send(Command::Weather(effect)) {
            log!("weather command channel closed: {error}");
            break;
        }
        for _ in 0..900 {
            if !ENABLED.load(Ordering::Relaxed) {
                break;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    let _ = sender.send(Command::Weather(None));
    unsafe {
        RoUninitialize();
    }
    RUNNING.store(false, Ordering::Relaxed);
}

fn invalid_response() -> windows::core::Error {
    windows::core::Error::new(
        windows::core::HRESULT(0x80004005u32 as i32),
        "Invalid Open-Meteo response",
    )
}

fn fetch_effect() -> windows::core::Result<Option<Effect>> {
    let locator = Geolocator::new()?;
    let position = locator.GetGeopositionAsync()?.join()?;
    let basic = position.Coordinate()?.Point()?.Position()?;
    let latitude = basic.Latitude;
    let longitude = basic.Longitude;
    if !latitude.is_finite() || !longitude.is_finite() || !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
        return Ok(None);
    }
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={latitude:.2}&longitude={longitude:.2}&current=temperature_2m,precipitation,weather_code,wind_speed_10m,wind_direction_10m&wind_speed_unit=ms&timezone=auto"
    );
    let clsid = unsafe { CLSIDFromProgID(w!("WinHttp.WinHttpRequest.5.1"))? };
    let request: IWinHttpRequest = unsafe { CoCreateInstance(&clsid, None, CLSCTX_INPROC_SERVER)? };
    let method = BSTR::from("GET");
    let url = BSTR::from(url);
    let synchronous = VARIANT::from(false);
    unsafe {
        request.SetTimeouts(5_000, 5_000, 5_000, 5_000)?;
        request.Open(&method, &url, &synchronous)?;
        request.Send(&VARIANT::default())?;
        if request.Status()? != 200 {
            return Ok(None);
        }
    }
    let response = unsafe { request.ResponseText()? }.to_string();
    let json: serde_json::Value = serde_json::from_str(&response).map_err(|_| invalid_response())?;
    let current = json.get("current").ok_or_else(invalid_response)?;
    let number = |key: &str| current.get(key).and_then(|value| value.as_f64());
    let weather_code = number("weather_code").ok_or_else(windows::core::Error::from_win32)? as u16;
    let precipitation_mm = number("precipitation").ok_or_else(windows::core::Error::from_win32)? as f32;
    let wind_speed_mps = number("wind_speed_10m").ok_or_else(windows::core::Error::from_win32)? as f32;
    let wind_direction_degrees = number("wind_direction_10m").ok_or_else(windows::core::Error::from_win32)? as u16;
    let temperature_c = number("temperature_2m").ok_or_else(windows::core::Error::from_win32)? as f32;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let observation = Observation { weather_code, precipitation_mm, wind_speed_mps, wind_direction_degrees, temperature_c, observed_at_unix: now };
    if !weather::is_fresh(observation.observed_at_unix, now, 1_200) {
        return Ok(None);
    }
    Ok(Some(weather::effect(observation)))
}
