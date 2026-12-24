//! Windows Ink: the pointer messages of the window, read through a subclass of its window procedure.

use std::collections::HashSet;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::time::Instant;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::Pointer::{
    GetPointerPenInfoHistory, GetPointerType, POINTER_FLAG_INCONTACT, POINTER_PEN_INFO,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, GWLP_WNDPROC, PEN_MASK_PRESSURE, PEN_MASK_TILT_X, PEN_MASK_TILT_Y,
    POINTER_INPUT_TYPE, PT_PEN, SetWindowLongPtrW, WM_POINTERDOWN, WM_POINTERUP, WM_POINTERUPDATE,
    WNDPROC,
};

use crate::record::{Path, Sample, qpc};

/// What one pointer message brought.
pub struct Batch {
    pub samples: Vec<Sample>,
    /// History entries the message carried (as GetPointerPenInfoHistory returned them).
    pub entries: u64,
    /// Entries of them that an earlier message had carried already.
    pub duplicates: u64,
}

static QUEUE: Mutex<Vec<Batch>> = Mutex::new(Vec::new());
static SEEN: Mutex<Option<HashSet<(u32, u64, u32)>>> = Mutex::new(None);
/// Pointer messages of pointers that are not a pen.
pub static NON_PEN_MESSAGES: AtomicU64 = AtomicU64::new(0);

/// The window procedure that was there before `install` (winit's).
static OLD_PROC: AtomicIsize = AtomicIsize::new(0);
/// Number of pointer messages (pen or not) seen so far; winit dispatches synchronously inside the
/// window procedure, so a winit event sees the number of the message it came from.
static MESSAGES: AtomicU64 = AtomicU64::new(0);

/// Puts `window_proc` in front of the window procedure of the window. user32 only: no comctl32.
pub fn install(hwnd: HWND) -> bool {
    // SAFETY: hwnd is the live window of this thread, and `window_proc` has the signature of a
    // window procedure. It stays in place as long as the window.
    let old = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, window_proc as *const () as isize) };
    OLD_PROC.store(old, Ordering::Relaxed);
    old != 0
}

/// The number of the pointer message being handled, 0 before the first.
pub fn message_number() -> u64 {
    MESSAGES.load(Ordering::Relaxed)
}

pub fn take() -> Vec<Batch> {
    std::mem::take(&mut *QUEUE.lock().expect("queue lock"))
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if matches!(msg, WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP) {
        MESSAGES.fetch_add(1, Ordering::Relaxed);
        handle(hwnd, wparam);
    }
    let old = OLD_PROC.load(Ordering::Relaxed);
    // SAFETY: `old` is the window procedure `SetWindowLongPtrW` returned, so it has the signature
    // of WNDPROC; the arguments are the ones this procedure got.
    unsafe {
        CallWindowProcW(
            std::mem::transmute::<isize, WNDPROC>(old),
            hwnd,
            msg,
            wparam,
            lparam,
        )
    }
}

fn handle(hwnd: HWND, wparam: WPARAM) {
    let arrival = Instant::now();
    let arrival_qpc = qpc();
    let id = (wparam.0 & 0xffff) as u32;

    let mut kind = POINTER_INPUT_TYPE::default();
    // SAFETY: `kind` is a valid out pointer for the call.
    if unsafe { GetPointerType(id, &mut kind) }.is_err() || kind != PT_PEN {
        NON_PEN_MESSAGES.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let mut count = 0u32;
    // SAFETY: with no buffer the call only reports how many entries the history holds.
    if unsafe { GetPointerPenInfoHistory(id, &mut count, None) }.is_err() || count == 0 {
        return;
    }
    let mut infos = vec![POINTER_PEN_INFO::default(); count as usize];
    // SAFETY: `infos` holds `count` entries, which is the size the call was told.
    if unsafe { GetPointerPenInfoHistory(id, &mut count, Some(infos.as_mut_ptr())) }.is_err() {
        return;
    }
    infos.truncate(count as usize);

    let mut guard = SEEN.lock().expect("seen lock");
    let seen = guard.get_or_insert_with(HashSet::new);
    if seen.len() > 100_000 {
        seen.clear();
    }
    let mut samples = Vec::new();
    let mut duplicates = 0;
    // The history comes newest first; points are logged oldest first.
    for info in infos.iter().rev() {
        let p = &info.pointerInfo;
        if !seen.insert((p.frameId, p.PerformanceCount, p.dwTime)) {
            duplicates += 1;
            continue;
        }
        let mut at = POINT {
            x: p.ptPixelLocation.x,
            y: p.ptPixelLocation.y,
        };
        // SAFETY: `at` is a valid POINT and hwnd is the window of this message.
        let _ = unsafe { ScreenToClient(hwnd, &mut at) };
        let pressure_raw = (info.penMask & PEN_MASK_PRESSURE != 0).then_some(info.pressure as i64);
        let tilt = (info.penMask & (PEN_MASK_TILT_X | PEN_MASK_TILT_Y) != 0)
            .then_some((info.tiltX as i64, info.tiltY as i64));
        samples.push(Sample {
            path: Path::Ink,
            own_time: Some(p.PerformanceCount),
            serial: Some(p.frameId as u64),
            arrival,
            arrival_qpc,
            x: at.x as f32,
            y: at.y as f32,
            pressure_raw,
            pressure: pressure_raw.map(|v| v as f32 / 1024.0),
            tilt,
            flags: format!(
                "ptr=0x{:x};pen=0x{:x};dwTime={}",
                p.pointerFlags.0, info.penFlags, p.dwTime
            ),
            contact: p.pointerFlags.contains(POINTER_FLAG_INCONTACT),
        });
    }
    drop(guard);
    QUEUE.lock().expect("queue lock").push(Batch {
        samples,
        entries: count as u64,
        duplicates,
    });
}

pub fn hwnd_from_raw(raw: isize) -> HWND {
    HWND(raw as *mut c_void)
}
