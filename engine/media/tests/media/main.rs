//! What `fugator-media` reads of pictures and films, as a program asks for it.

mod films;
mod pictures;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use fugator::media::{Media, Opened, Opening};
use fugator::medium::{Fit, Inside};
use fugator_media::Files;

/// A folder of its own, which goes with the test.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("fugator-media-{}-{count}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        Folder(folder)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Reads a source, whose pictures are to lie on a raster of this size.
fn opens(
    of: &Files,
    kind: &'static str,
    path: &Path,
    files: &[String],
    size: Option<[u32; 2]>,
) -> Result<Opened, String> {
    of.opens(&Opening {
        kind,
        path,
        files,
        size,
        fit: Fit::Contain,
        loops: false,
    })
}

fn inside(of: &Opened) -> Arc<dyn Inside> {
    Arc::clone(of.medium.inside().unwrap())
}

/// The number of 8 bits that this much light has in a file of sRGB.
fn number_of(light: f32) -> f32 {
    let with_a_curve = match light <= 0.0031308 {
        true => light * 12.92,
        false => 1.055 * light.powf(1.0 / 2.4) - 0.055,
    };
    with_a_curve * 255.0
}

/// Asks as the ticks do until there is something.
fn soon<T>(mut of: impl FnMut() -> Option<T>) -> T {
    let begin = Instant::now();
    loop {
        if let Some(it) = of() {
            return it;
        }
        assert!(begin.elapsed() < Duration::from_secs(20), "it never comes");
        std::thread::sleep(Duration::from_millis(2));
    }
}
