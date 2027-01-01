//! WinTab: Wintab32.dll loaded at run time, structures and constants from wintab_lite.

use std::ffi::c_void;
use std::time::Instant;

use libloading::Library;
use wintab_lite::{AXIS, Bitmask, CString40, CXO, DVC, LOGCONTEXT, WTI, WTPKT};

use crate::record::{Path, Sample, qpc};

/// The packet as the context below asks for it, as 32-bit words. The fields come in the order of
/// wintab.h: status, time, serial number, buttons, x, y, normal pressure, and, only if the context
/// asks for it, orientation (azimuth, altitude, twist). 7 words, or 10 with orientation.
const WORDS_PLAIN: usize = 7;
const WORDS_ORIENT: usize = 10;

type InfoFn = unsafe extern "system" fn(u32, u32, *mut c_void) -> u32;
type OpenFn = unsafe extern "system" fn(isize, *mut LOGCONTEXT, i32) -> *mut c_void;
type CloseFn = unsafe extern "system" fn(*mut c_void) -> i32;
type PacketsGetFn = unsafe extern "system" fn(*mut c_void, i32, *mut c_void) -> i32;
type GetFn = unsafe extern "system" fn(*mut c_void, *mut LOGCONTEXT) -> i32;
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
    orient: bool,
    stride: usize,
    buf: Vec<u32>,
    pub queue_overflows: u64,
    /// Packets with pressure above 0 whose tip button (button 0) is not down.
    pub pressure_without_tip: u64,
    /// Packets with the tip button down and pressure 0.
    pub tip_without_pressure: u64,
}

/// The size WTInfo reports for an item (0: the item does not exist), without writing anything.
fn info_size(f: InfoFn, category: u32, index: u32) -> usize {
    // SAFETY: with no output buffer WTInfo only returns the size of the item.
    unsafe { f(category, index, std::ptr::null_mut()) as usize }
}

/// An item of type T; None if it does not exist or its size is not that of T. The size is asked
/// first, so WTInfo never writes more than T holds.
fn info<T: Default + Copy>(f: InfoFn, category: u32, index: u32) -> Option<T> {
    if info_size(f, category, index) != std::mem::size_of::<T>() {
        return None;
    }
    let mut v = T::default();
    // SAFETY: `v` is a T, and the size WTInfo reports for this item is that of T (checked above).
    unsafe { f(category, index, &mut v as *mut T as *mut c_void) };
    Some(v)
}

fn orientation_axes(o: Option<[AXIS; 3]>) -> bool {
    o.is_some_and(|o| o[0].axMax > o[0].axMin || o[1].axMax > o[1].axMin)
}

/// The context to open: what the device's default system context gives, asking for the packet
/// data below, with orientation only if `orient`.
fn context(base: &LOGCONTEXT, orient: bool) -> LOGCONTEXT {
    let mut lc = *base;
    let mut data = WTPKT::STATUS
        | WTPKT::TIME
        | WTPKT::SERIAL_NUMBER
        | WTPKT::BUTTONS
        | WTPKT::X
        | WTPKT::Y
        | WTPKT::NORMAL_PRESSURE;
    let mut mask = WTPKT::X | WTPKT::Y | WTPKT::NORMAL_PRESSURE;
    if orient {
        data |= WTPKT::ORIENTATION;
        mask |= WTPKT::ORIENTATION;
    }
    let mut name40 = CString40::default();
    name40.write_str("s1-pen");
    lc.lcName = name40;
    lc.lcOptions = CXO::SYSTEM;
    lc.lcPktData = data;
    lc.lcPktMode = WTPKT::empty();
    lc.lcMoveMask = mask;
    lc.lcBtnDnMask = Bitmask(!0);
    lc.lcBtnUpMask = Bitmask(!0);
    lc.lcOutOrgXYZ.x = 0;
    lc.lcOutOrgXYZ.y = 0;
    lc.lcOutExtXYZ.x = OUT_RANGE;
    lc.lcOutExtXYZ.y = OUT_RANGE;
    lc
}

impl Wintab {
    /// Opens a context on the window, prints what WTInfo says. Errors are reasons in words.
    pub fn open(hwnd: isize) -> Result<Wintab, String> {
        // SAFETY: loading a driver DLL runs its initialisation; that is what this path is for.
        let lib = unsafe { Library::new("Wintab32.dll") }
            .map_err(|e| format!("Wintab32.dll cannot be loaded: {e}"))?;
        // SAFETY: the names and the signatures are those of wintab.h.
        let (info_fn, open_fn, close_fn, packets_get_fn, queue_set_fn, get_fn) = unsafe {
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
                lib.get::<GetFn>(b"WTGetA\0").ok().map(|s| *s),
            )
        };

        // SAFETY: with no output buffer WTInfo only returns the size of the item.
        let no_tablet = unsafe { info_fn(0, 0, std::ptr::null_mut()) } == 0;
        if no_tablet {
            return Err("WTInfo reports no Wintab interface (no tablet or no driver)".to_string());
        }

        let mut lc = LOGCONTEXT::default();
        let size = std::mem::size_of::<LOGCONTEXT>();
        let got = info_size(info_fn, WTI::DEFSYSCTX as u32, 0);
        if got != size {
            return Err(format!(
                "WTInfo gave {got} bytes for the default system context, expected {size}"
            ));
        }
        // SAFETY: lc is a LOGCONTEXT, and WTInfo said this item has the size of one.
        unsafe {
            info_fn(
                WTI::DEFSYSCTX as u32,
                0,
                &mut lc as *mut LOGCONTEXT as *mut c_void,
            )
        };

        let dev = WTI::DEVICES as u32 + lc.lcDevice;
        let name = match info_size(info_fn, dev, DVC::NAME as u32) {
            0 => "?".to_string(),
            n => {
                let mut buf = vec![0u8; n];
                // SAFETY: the buffer has the size WTInfo reported for the name.
                let w = unsafe { info_fn(dev, DVC::NAME as u32, buf.as_mut_ptr() as *mut c_void) }
                    as usize;
                let text = &buf[..w.min(n)];
                let end = text.iter().position(|&b| b == 0).unwrap_or(text.len());
                String::from_utf8_lossy(&text[..end]).to_string()
            }
        };
        let rate = info::<u32>(info_fn, dev, DVC::PKTRATE as u32);
        let pressure = info::<AXIS>(info_fn, dev, DVC::NPRESSURE as u32);
        let orientation = info::<[AXIS; 3]>(info_fn, dev, DVC::ORIENTATION as u32);
        let pkt_data =
            info::<u32>(info_fn, dev, DVC::PKTDATA as u32).map(WTPKT::from_bits_truncate);
        println!("wintab: device {name:?}");
        println!("wintab: packet rate (WTInfo, max) {rate:?} Hz");
        match pressure {
            Some(a) => println!("wintab: pressure range {}..{}", a.axMin, a.axMax),
            None => println!("wintab: pressure range not reported"),
        }
        match orientation {
            Some(o) => println!(
                "wintab: orientation azimuth {}..{}, altitude {}..{}, twist {}..{}",
                o[0].axMin, o[0].axMax, o[1].axMin, o[1].axMax, o[2].axMin, o[2].axMax,
            ),
            None => println!("wintab: orientation not reported"),
        }
        if let Some(d) = pkt_data {
            println!(
                "wintab: always available: pressure {}, orientation {}",
                d.contains(WTPKT::NORMAL_PRESSURE),
                d.contains(WTPKT::ORIENTATION)
            );
        }

        // Asking for data the device lacks makes WTOpen fail, so orientation is asked for only if
        // WTInfo says the device has it, and if WTOpen still fails, once more without it.
        let can_orient = orientation_axes(orientation)
            && pkt_data.is_none_or(|d| d.contains(WTPKT::ORIENTATION));
        // SAFETY: hwnd is the live window, the context a complete LOGCONTEXT; 1 enables it.
        let mut asked = context(&lc, can_orient);
        let mut orient = can_orient;
        let mut ctx = unsafe { open_fn(hwnd, &mut asked, 1) };
        if ctx.is_null() && can_orient {
            println!("wintab: WTOpen refused the context with orientation, trying without it");
            orient = false;
            asked = context(&lc, false);
            // SAFETY: as above.
            ctx = unsafe { open_fn(hwnd, &mut asked, 1) };
        }
        if ctx.is_null() {
            return Err("WTOpen failed (the driver refused the context)".to_string());
        }
        println!("wintab: context open, orientation in packets: {orient}");
        // The rate that counts is the one the driver set in the context, not the one asked for.
        let mut actual = asked;
        match get_fn {
            // SAFETY: ctx is the context just opened and `actual` a LOGCONTEXT.
            Some(get) if unsafe { get(ctx, &mut actual) } != 0 => {
                println!("wintab: packet rate of the context {} Hz", actual.lcPktRate)
            }
            _ => println!(
                "wintab: packet rate of the context not read back (WTGetA unavailable or failed)"
            ),
        }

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
                    // SAFETY: ctx was opened above and is closed once.
                    let _ = unsafe { close_fn(ctx) };
                    return Err("WTQueueSizeSet refused every size; it deletes the old queue before it tries a new one, so the context has no queue".to_string());
                }
            }
        }

        Ok(Wintab {
            _lib: lib,
            ctx,
            close: close_fn,
            packets_get: packets_get_fn,
            pressure_max: pressure.map_or(1024.0, |a| a.axMax.max(1) as f32),
            orient,
            stride: if orient { WORDS_ORIENT } else { WORDS_PLAIN },
            buf: vec![0; BATCH * if orient { WORDS_ORIENT } else { WORDS_PLAIN }],
            queue_overflows: 0,
            pressure_without_tip: 0,
            tip_without_pressure: 0,
        })
    }

    /// Reads every packet waiting in the queue, oldest first. `size` is the window's client size.
    pub fn poll(&mut self, size: (f32, f32)) -> Vec<Sample> {
        let mut out = Vec::new();
        loop {
            let arrival = Instant::now();
            let arrival_qpc = qpc();
            // SAFETY: buf holds BATCH packets of `stride` words, the layout the context asks for.
            let n = unsafe {
                (self.packets_get)(self.ctx, BATCH as i32, self.buf.as_mut_ptr() as *mut c_void)
            };
            let n = (n.max(0) as usize).min(BATCH);
            for w in self.buf[..n * self.stride].chunks_exact(self.stride) {
                let (status, time, serial, buttons) = (w[0], w[1], w[2], w[3]);
                let (x, y, pressure) = (w[4] as i32, w[5] as i32, w[6]);
                if status & 0b10 != 0 {
                    self.queue_overflows += 1;
                }
                // The tip is button 0, as for the other paths; pressure is only logged.
                let contact = buttons & 1 != 0;
                if pressure > 0 && !contact {
                    self.pressure_without_tip += 1;
                }
                if contact && pressure == 0 {
                    self.tip_without_pressure += 1;
                }
                let tilt = self
                    .orient
                    .then(|| (w[7] as i32 as i64, w[8] as i32 as i64));
                let twist = if self.orient { w[9] as i32 } else { 0 };
                out.push(Sample {
                    path: Path::Wintab,
                    own_time: Some(time as u64),
                    serial: Some(serial as u64),
                    arrival,
                    arrival_qpc,
                    x: x as f32 / OUT_RANGE as f32 * size.0,
                    // Wintab counts y upwards.
                    y: (1.0 - y as f32 / OUT_RANGE as f32) * size.1,
                    pressure_raw: Some(pressure as i64),
                    pressure: Some(pressure as f32 / self.pressure_max),
                    tilt,
                    flags: format!("buttons=0x{buttons:x};status=0x{status:x};twist={twist}"),
                    contact,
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
