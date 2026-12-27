//! Lightweight process telemetry for the Windows overlay. Samples are taken once a minute,
//! outside the frame loop, so measurement itself does not burden animation frames.

use std::ffi::c_void;
use std::mem::size_of;
use std::time::Instant;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FileTime {
    low: u32,
    high: u32,
}

impl FileTime {
    fn ticks(self) -> u64 {
        (u64::from(self.high) << 32) | u64::from(self.low)
    }
}

#[repr(C)]
#[derive(Default)]
struct MemoryCountersEx {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_usage: usize,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn GetProcessTimes(
        process: *mut c_void,
        creation: *mut FileTime,
        exit: *mut FileTime,
        kernel: *mut FileTime,
        user: *mut FileTime,
    ) -> i32;
}

#[link(name = "psapi")]
unsafe extern "system" {
    fn GetProcessMemoryInfo(process: *mut c_void, counters: *mut MemoryCountersEx, size: u32) -> i32;
}

pub struct Sample {
    pub cpu_percent: Option<f32>,
    pub working_set_mb: f32,
    pub private_mb: f32,
}

pub struct Monitor {
    previous_cpu: Option<(u64, Instant)>,
}

impl Monitor {
    pub const fn new() -> Self {
        Self { previous_cpu: None }
    }

    /// Reads process counters on demand; callers should sample infrequently, not per frame.
    pub fn sample(&mut self) -> Option<Sample> {
        let process = unsafe { GetCurrentProcess() };
        let mut creation = FileTime::default();
        let mut exit = FileTime::default();
        let mut kernel = FileTime::default();
        let mut user = FileTime::default();
        if unsafe { GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) } == 0 {
            return None;
        }

        let mut memory = MemoryCountersEx { cb: size_of::<MemoryCountersEx>() as u32, ..Default::default() };
        let memory_size = memory.cb;
        if unsafe { GetProcessMemoryInfo(process, &mut memory, memory_size) } == 0 {
            return None;
        }

        let now = Instant::now();
        let cpu_ticks = kernel.ticks() + user.ticks();
        let cpu_percent = self.previous_cpu.map(|(previous, at)| {
            let elapsed = now.duration_since(at).as_secs_f32();
            let cpu_seconds = cpu_ticks.saturating_sub(previous) as f32 / 10_000_000.0;
            let cores = std::thread::available_parallelism().map_or(1, usize::from) as f32;
            if elapsed > 0.0 { (cpu_seconds / (elapsed * cores) * 100.0).clamp(0.0, 100.0) } else { 0.0 }
        });
        self.previous_cpu = Some((cpu_ticks, now));

        const MIB: f32 = 1024.0 * 1024.0;
        Some(Sample {
            cpu_percent,
            working_set_mb: memory.working_set_size as f32 / MIB,
            private_mb: memory.private_usage as f32 / MIB,
        })
    }
}
