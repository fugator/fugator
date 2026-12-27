//! What there is to say where nobody reads standard error: at a double click Windows starts a program without a
//! console.

use std::panic::{set_hook, take_hook};
use std::sync::{Mutex, PoisonError};

use fugator::line::aside;

/// The last panic, with its place.
static PANIC: Mutex<Option<String>> = Mutex::new(None);

/// What devices have told, until the window takes it.
static TOLD: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Takes a line that a device tells about itself, for the window and for standard error. A device is opened by a
/// function that holds nothing (`fugator::command::Opens`), so the line waits here.
pub fn tell(line: &str) {
    aside(&format!("{line}\n"));
    let mut told = TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    told.push(line.to_string());
}

/// The lines since the last time.
pub fn told() -> Vec<String> {
    std::mem::take(&mut TOLD.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Keeps what a panic says from now on, beside what standard error gets of it.
pub fn keep_panics() {
    let before = take_hook();
    set_hook(Box::new(move |panic| {
        before(panic);
        *PANIC.lock().unwrap_or_else(PoisonError::into_inner) = Some(panic.to_string());
    }));
}

/// What the last panic said.
pub fn last_panic() -> String {
    let last = PANIC.lock().unwrap_or_else(PoisonError::into_inner).clone();
    last.unwrap_or_else(|| "nobody kept what it said".to_string())
}

/// Says why there is no window, or none any more: on standard error, and where nobody reads that, in the editor that
/// Windows brings.
pub fn fails(problem: &str) {
    aside(&format!("{problem}\n"));
    #[cfg(windows)]
    if !is_heard() {
        let file = std::env::temp_dir().join("fugator-window.txt");
        if std::fs::write(&file, problem).is_ok() {
            // Without the editor there is nobody left to tell.
            let _ = std::process::Command::new("notepad.exe").arg(file).spawn();
        }
    }
}

/// Whether someone can read standard error, be it in a console or in a file.
pub fn is_heard() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        !std::io::stderr().as_raw_handle().is_null()
    }
    #[cfg(not(windows))]
    true
}
