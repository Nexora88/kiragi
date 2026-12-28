//! Instantaneous microphone peak-level meter. No audio samples are captured or retained.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use crate::log;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{eCapture, eConsole, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};

static ENABLED: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);
static LEVEL: AtomicU32 = AtomicU32::new(0);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    if !on {
        LEVEL.store(0, Ordering::Relaxed);
        return;
    }
    if RUNNING.swap(true, Ordering::Relaxed) {
        return;
    }
    if std::thread::Builder::new()
        .name("microphone-level".into())
        .spawn(run)
        .is_err()
    {
        RUNNING.store(false, Ordering::Relaxed);
        ENABLED.store(false, Ordering::Relaxed);
        log!("microphone level worker could not start");
    }
}

/// Current peak meter level, rounded to 0-100. No samples or history are exposed.
pub fn level_percent() -> u8 {
    LEVEL.load(Ordering::Relaxed).min(100) as u8
}

fn run() {
    let initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    if !initialized {
        log!("microphone level COM initialization failed");
        ENABLED.store(false, Ordering::Relaxed);
        RUNNING.store(false, Ordering::Relaxed);
        return;
    }

    let meter = unsafe {
        CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .and_then(|enumerator| enumerator.GetDefaultAudioEndpoint(eCapture, eConsole))
            .and_then(|device| device.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None))
    };

    let Ok(meter) = meter else {
        log!("microphone peak meter unavailable; check Windows microphone privacy permissions and the default input device");
        ENABLED.store(false, Ordering::Relaxed);
        LEVEL.store(0, Ordering::Relaxed);
        unsafe {
            CoUninitialize();
        }
        RUNNING.store(false, Ordering::Relaxed);
        return;
    };

    while ENABLED.load(Ordering::Relaxed) {
        let percent = unsafe { meter.GetPeakValue() }
            .map(|value| (value.clamp(0.0, 1.0) * 100.0).round() as u32)
            .unwrap_or(0);
        LEVEL.store(percent.min(100), Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(100));
    }

    LEVEL.store(0, Ordering::Relaxed);
    drop(meter);
    unsafe {
        CoUninitialize();
    }
    RUNNING.store(false, Ordering::Relaxed);
}
