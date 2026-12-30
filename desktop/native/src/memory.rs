//! Windows memory policy. Only discard reusable buffers, never live scenes.
#[cfg(windows)]
pub fn constrained() -> bool {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the structure has the SDK size and lives through the call.
    (unsafe { GlobalMemoryStatusEx(&mut status) != 0 })
        && (status.ullTotalPhys <= (8_u64 << 30) || status.ullAvailPhys < (2_u64 << 30))
}

#[cfg(not(windows))]
pub fn constrained() -> bool { false }

#[cfg(windows)]
pub fn reclaim() {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::System::Memory::{GetProcessHeap, HeapOptimizeResources, HeapSetInformation};
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let Ok(mut last) = LAST.try_lock() else { return };
    if last.is_some_and(|when| when.elapsed() < Duration::from_secs(15)) { return; }
    *last = Some(Instant::now());
    // HEAP_OPTIMIZE_RESOURCES_INFORMATION (winnt.h): Version 1, Flags 0.
    // This returns free heap pages without evicting the app's live working set.
    let info = [1u32, 0u32];
    // SAFETY: use this process's heap and pass a valid two-DWORD structure.
    unsafe {
        HeapSetInformation(GetProcessHeap(), HeapOptimizeResources,
            info.as_ptr().cast(), std::mem::size_of_val(&info));
    }
}
