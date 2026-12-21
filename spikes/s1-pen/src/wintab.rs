//! WinTab: Wintab32.dll loaded at run time, structures and constants from wintab_lite.

use std::ffi::c_void;
use std::time::Instant;

use libloading::Library;
use wintab_lite::{AXIS, Bitmask, CString40, CXO, DVC, LOGCONTEXT, WTI, WTPKT};

use crate::record::{Path, Sample, qpc};

/// The packet as the context below asks for it. The fields come in the order of wintab.h:
/// status, time, serial number, buttons, x, y, normal pressure, orientation.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Packet {
    status: u32,
    time: u32,
    serial: u32,
    buttons: u32,
    x: i32,
    y: i32,
    pressure: u32,
    azimuth: i32,
    altitude: i32,
    twist: i32,
}

type InfoFn = unsafe extern "system" fn(u32, u32, *mut c_void) -> u32;
type OpenFn = unsafe extern "system" fn(isize, *mut LOGCONTEXT, i32) -> *mut c_void;
type CloseFn = unsafe extern "system" fn(*mut c_void) -> i32;
type PacketsGetFn = unsafe extern "system" fn(*mut c_void, i32, *mut c_void) -> i32;
type QueueSizeSetFn = unsafe extern "system" fn(*mut c_void, i32) -> i32;

/// Largest value of the packet range the program maps to 0..65535 (see `open`).
const OUT_RANGE: i32 = 65535;
const BATCH: usize = 512;

pub struct Wintab {
    _lib: Library,
    ctx: *mut c_void,
    close: CloseFn,
    packets_get: PacketsGetFn,
    pressure_max: f32,
    has_tilt: bool,
    buf: Vec<Packet>,
    pub queue_overflows: u64,
}

fn info<T: Default + Copy>(f: InfoFn, category: u32, index: u32) -> Option<T> {
    let mut v = T::default();
    // SAFETY: `v` is a T, and WTInfo writes at most the size it reports for this item; the size is
    // checked below against T.
    let n = unsafe { f(category, index, &mut v as *mut T as *mut c_void) };
    (n as usize == std::mem::size_of::<T>()).then_some(v)
}

impl Wintab {
    /// Opens a context on the window, prints what WTInfo says. Errors are reasons in words.
    pub fn open(hwnd: isize) -> Result<Wintab, String> {
        // SAFETY: loading a driver DLL runs its initialisation; that is what this path is for.
        let lib = unsafe { Library::new("Wintab32.dll") }
            .map_err(|e| format!("Wintab32.dll cannot be loaded: {e}"))?;
        // SAFETY: the names and the signatures are those of wintab.h.
        let (info_fn, open_fn, close_fn, packets_get_fn, queue_set_fn) = unsafe {
            let sym = |name: &[u8]| format!("symbol {} missing", String::from_utf8_lossy(name));
            (
                *lib.get::<InfoFn>(b"WTInfoA\0")
                    .map_err(|_| sym(b"WTInfoA"))?,
                *lib.get::<OpenFn>(b"WTOpenA\0")
                    .map_err(|_| sym(b"WTOpenA"))?,
                *lib.get::<CloseFn>(b"WTClose\0")
                    .map_err(|_| sym(b"WTClose"))?,
                *lib.get::<PacketsGetFn>(b"WTPacketsGet\0")
                    .map_err(|_| sym(b"WTPacketsGet"))?,
                lib.get::<QueueSizeSetFn>(b"WTQueueSizeSet\0")
                    .ok()
                    .map(|s| *s),
            )
        };

        // SAFETY: with no output buffer WTInfo only returns the size of the item.
        let no_tablet = unsafe { info_fn(0, 0, std::ptr::null_mut()) } == 0;
        if no_tablet {
            return Err("WTInfo reports no Wintab interface (no tablet or no driver)".to_string());
        }

        let mut lc = LOGCONTEXT::default();
        let size = std::mem::size_of::<LOGCONTEXT>() as u32;
        // SAFETY: lc is a LOGCONTEXT, which is what this item is.
        let got = unsafe {
            info_fn(
                WTI::DEFSYSCTX as u32,
                0,
                &mut lc as *mut LOGCONTEXT as *mut c_void,
            )
        };
        if got != size {
            return Err(format!(
                "WTInfo gave {got} bytes for the default system context, expected {size}"
            ));
        }

        let dev = WTI::DEVICES as u32 + lc.lcDevice;
        let mut name = [0u8; 256];
        // SAFETY: the buffer is large enough for any device name.
        let n =
            unsafe { info_fn(dev, DVC::NAME as u32, name.as_mut_ptr() as *mut c_void) } as usize;
        let name = String::from_utf8_lossy(&name[..n.saturating_sub(1).min(255)]).to_string();
        let rate = info::<u32>(info_fn, dev, DVC::PKTRATE as u32);
        let pressure = info::<AXIS>(info_fn, dev, DVC::NPRESSURE as u32);
        let orientation = info::<[AXIS; 3]>(info_fn, dev, DVC::ORIENTATION as u32);
        let pkt_data = info::<u32>(info_fn, dev, DVC::PKTDATA as u32);
        println!("wintab: device {name:?}");
        println!("wintab: packet rate (WTInfo, max) {rate:?} Hz");
        match pressure {
            Some(a) => println!("wintab: pressure range {}..{}", a.axMin, a.axMax),
            None => println!("wintab: pressure range not reported"),
        }
        match orientation {
            Some(o) => println!(
                "wintab: orientation azimuth {}..{}, altitude {}..{}, twist {}..{} (tilt supported: {})",
                o[0].axMin,
                o[0].axMax,
                o[1].axMin,
                o[1].axMax,
                o[2].axMin,
                o[2].axMax,
                o[0].axMax > o[0].axMin || o[1].axMax > o[1].axMin
            ),
            None => println!("wintab: orientation not reported (tilt supported: no)"),
        }
        if let Some(d) = pkt_data {
            let d = WTPKT::from_bits_truncate(d);
            println!(
                "wintab: always available: pressure {}, orientation {}",
                d.contains(WTPKT::NORMAL_PRESSURE),
                d.contains(WTPKT::ORIENTATION)
            );
        }

        let data = WTPKT::STATUS
            | WTPKT::TIME
            | WTPKT::SERIAL_NUMBER
            | WTPKT::BUTTONS
            | WTPKT::X
            | WTPKT::Y
            | WTPKT::NORMAL_PRESSURE
            | WTPKT::ORIENTATION;
        let mut name40 = CString40::default();
        name40.write_str("s1-pen");
        lc.lcName = name40;
        lc.lcOptions = CXO::SYSTEM;
        lc.lcPktData = data;
        lc.lcPktMode = WTPKT::empty();
        lc.lcMoveMask = WTPKT::X | WTPKT::Y | WTPKT::NORMAL_PRESSURE | WTPKT::ORIENTATION;
        lc.lcBtnDnMask = Bitmask(!0);
        lc.lcBtnUpMask = Bitmask(!0);
        lc.lcOutOrgXYZ.x = 0;
        lc.lcOutOrgXYZ.y = 0;
        lc.lcOutExtXYZ.x = OUT_RANGE;
        lc.lcOutExtXYZ.y = OUT_RANGE;

        // SAFETY: hwnd is the live window, lc a complete LOGCONTEXT; 1 enables the context.
        let ctx = unsafe { open_fn(hwnd, &mut lc, 1) };
        if ctx.is_null() {
            return Err("WTOpen failed (the driver refused the context)".to_string());
        }
        println!(
            "wintab: context open, packet rate of the context {} Hz",
            lc.lcPktRate
        );

        if let Some(set) = queue_set_fn {
            let mut set_to = None;
            for size in [32768, 16384, 8192, 4096, 2048, 1024, 512, 256, 128] {
                // SAFETY: ctx is the context just opened.
                if unsafe { set(ctx, size) } != 0 {
                    set_to = Some(size);
                    break;
                }
            }
            match set_to {
                Some(s) => println!("wintab: packet queue enlarged to {s}"),
                None => {
                    println!("wintab: WTQueueSizeSet refused every size, queue stays as it was")
                }
            }
        }

        Ok(Wintab {
            _lib: lib,
            ctx,
            close: close_fn,
            packets_get: packets_get_fn,
            pressure_max: pressure.map_or(1024.0, |a| a.axMax.max(1) as f32),
            has_tilt: orientation
                .is_some_and(|o| o[0].axMax > o[0].axMin || o[1].axMax > o[1].axMin),
            buf: vec![Packet::default(); BATCH],
            queue_overflows: 0,
        })
    }

    /// Reads every packet waiting in the queue, oldest first. `size` is the window's client size.
    pub fn poll(&mut self, size: (f32, f32)) -> Vec<Sample> {
        let mut out = Vec::new();
        loop {
            let arrival = Instant::now();
            let arrival_qpc = qpc();
            // SAFETY: buf holds BATCH packets of the layout the context asks for.
            let n = unsafe {
                (self.packets_get)(self.ctx, BATCH as i32, self.buf.as_mut_ptr() as *mut c_void)
            };
            let n = n.max(0) as usize;
            for p in &self.buf[..n] {
                if p.status & 0b10 != 0 {
                    self.queue_overflows += 1;
                }
                out.push(Sample {
                    path: Path::Wintab,
                    own_time: Some(p.time as u64),
                    serial: Some(p.serial as u64),
                    arrival,
                    arrival_qpc,
                    x: p.x as f32 / OUT_RANGE as f32 * size.0,
                    // Wintab counts y upwards.
                    y: (1.0 - p.y as f32 / OUT_RANGE as f32) * size.1,
                    pressure_raw: Some(p.pressure as i64),
                    pressure: Some(p.pressure as f32 / self.pressure_max),
                    tilt: self
                        .has_tilt
                        .then_some((p.azimuth as i64, p.altitude as i64)),
                    flags: format!(
                        "buttons=0x{:x};status=0x{:x};twist={}",
                        p.buttons, p.status, p.twist
                    ),
                    contact: p.pressure > 0,
                });
            }
            if n < BATCH {
                break;
            }
        }
        out
    }
}

impl Drop for Wintab {
    fn drop(&mut self) {
        // SAFETY: ctx was opened by this value and is closed once.
        let _ = unsafe { (self.close)(self.ctx) };
    }
}
