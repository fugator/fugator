//! The light of a program that performs, which goes on while the program does not compute (FALLBACK-04): while a tick
//! takes long, and in a window also while no program performs, because it has ended or broken down. Each lamp shows
//! what it was given last, and then what stands behind its `:fallback`.

use std::fmt;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::command::Told;
pub use crate::last::sends_the_last_light;
use crate::network::Network;
use crate::play::Peripheral;
use crate::project::Project;

/// How long whoever keeps the light waits before looking again whether some is due.
const PAUSE: Duration = Duration::from_millis(10);

/// The light of a window. A project that has it ([`crate::project::Project::with_lighting`]) hands it on: what it sent
/// when it has performed goes on until the next one has begun, or until nobody has the light any more.
#[derive(Clone, Default)]
pub struct Lighting(Arc<Kept>);

#[derive(Default)]
struct Kept {
    network: Arc<Mutex<Network>>,
    /// What ends the thread that keeps the light, which is there once a program has lamps.
    keeper: Mutex<Option<(Sender<()>, JoinHandle<()>)>>,
}

impl fmt::Debug for Lighting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Lighting")
    }
}

impl PartialEq for Lighting {
    fn eq(&self, other: &Lighting) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Lighting {}

impl Drop for Kept {
    fn drop(&mut self) {
        let keeper = self.keeper.get_mut();
        if let Some((ends, thread)) = keeper.unwrap_or_else(PoisonError::into_inner).take() {
            drop(ends);
            let _ = thread.join();
        }
    }
}

/// The devices that a program which performs opens over the network, a serial port and the window. Once it is over they
/// are closed, but for those with lamps.
pub(crate) struct Devices(Lighting);

impl Devices {
    pub(crate) fn of(project: &Project) -> Devices {
        let devices = Devices(project.lighting().cloned().unwrap_or_default());
        devices.now().begins(project);
        devices
    }

    /// How they are now. As long as someone has the answer, no light goes out but from there.
    pub(crate) fn now(&self) -> MutexGuard<'_, Network> {
        held(&self.0.0.network)
    }

    /// [`Network::opens`], where the light of before goes on while it waits.
    pub(crate) fn opens(&self, devices: &[Peripheral], patience: Duration) -> Vec<Told> {
        let until = Instant::now() + patience;
        let mut told = self.now().opens(devices);
        while self.now().is_opening() && Instant::now() < until {
            // Whoever keeps the light has the devices meanwhile.
            std::thread::sleep(PAUSE);
            told.extend(self.now().are_opened());
        }
        if self.now().has_lamps() {
            self.0.0.is_kept();
        }
        told
    }
}

impl Drop for Devices {
    fn drop(&mut self) {
        self.now().ends();
    }
}

impl Kept {
    /// From now on the light goes on by itself.
    fn is_kept(&self) {
        held(&self.keeper).get_or_insert_with(|| {
            let (ends, is_over) = channel();
            let network = Arc::clone(&self.network);
            let thread = std::thread::spawn(move || {
                while let Err(RecvTimeoutError::Timeout) = is_over.recv_timeout(PAUSE) {
                    held(&network).goes_on();
                }
            });
            (ends, thread)
        });
    }
}

/// What a lock holds. Where a thread broke down holding it, the devices are still those that were open.
fn held<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}
