//! Count-only global keyboard activity sampling for the optional wind effect.
//! The low-level hook deliberately never dereferences KBDLLHOOKSTRUCT: keycodes, characters,
//! text, window titles and input contents are neither read nor retained.

use crate::log;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, MSG, PostThreadMessageW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_QUIT, WM_SYSKEYDOWN,
};
static ENABLED: AtomicBool = AtomicBool::new(false);
static COUNT: AtomicU32 = AtomicU32::new(0);
static THREAD: AtomicU32 = AtomicU32::new(0);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    let thread = THREAD.load(Ordering::Relaxed);
    if on && thread == 0 {
        THREAD.store(u32::MAX, Ordering::Relaxed);
        let _ = std::thread::Builder::new().name("keyboard-wind".into()).spawn(|| unsafe {
            THREAD.store(GetCurrentThreadId(), Ordering::Relaxed);
            let Ok(instance) = GetModuleHandleW(None) else {
                THREAD.store(0, Ordering::Relaxed);
                return;
            };
            let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), Some(instance.into()), 0) {
                Ok(hook) => hook,
                Err(error) => {
                    log!("keyboard wind unavailable: {error}");
                    THREAD.store(0, Ordering::Relaxed);
                    return;
                }
            };
            if !ENABLED.load(Ordering::Relaxed) {
                let _ = UnhookWindowsHookEx(hook);
                THREAD.store(0, Ordering::Relaxed);
                return;
            }
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            let _ = UnhookWindowsHookEx(hook);
            THREAD.store(0, Ordering::Relaxed);
        });
    } else if !on && thread != 0 {
        THREAD.store(0, Ordering::Relaxed);
        unsafe {
            let _ = PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        COUNT.store(0, Ordering::Relaxed);
    }
}

/// Returns only the number of keydown events since the previous sample.
pub fn take_count() -> u16 {
    COUNT.swap(0, Ordering::Relaxed).min(u16::MAX as u32) as u16
}

unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && ENABLED.load(Ordering::Relaxed) && matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        let _ = COUNT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| Some(value.saturating_add(1)));
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}
