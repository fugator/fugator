//! The devices for MIDI of this computer. They come and go while a program plays, and the system says nothing of that, so
//! a thread looks for them again and again.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use fugator::media::{Instruments, Midi, Synth};
use midir::{
    ConnectErrorKind, Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection,
};

use crate::held::{Held, Problem};
use crate::locked;

/// How the engine is called where other programs see it.
const OURS: &str = "fugator";
/// How often a thread looks which devices are there. One that comes back can be known by the same as before, so that it
/// has to look while it is away; and with USB that is longer, as a plug has to be in for a tenth of a second before the
/// system asks what it is (USB 2.0, section 7.1.7.3).
const LOOKS: Duration = Duration::from_millis(100);
/// How often it tries again to open one that could not be opened.
const TRIES: Duration = Duration::from_secs(1);
/// How many messages one takes in at once; those behind them wait.
const AT_ONCE: usize = 1000;
/// Linux has a device of its own that gives what it takes, so that nobody plays on it.
const THROUGH: &str = "Midi Through";
/// What says on Linux that the system knows MIDI. Without it the library for it writes to the error output each time.
const SEQUENCER: &str = "/dev/snd/seq";

const NONE: &str = "this computer has no device for MIDI";

/// A device, or one of several that lie in one box.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Port {
    /// It has this as long as it is there, and no other one has it. When it comes back, it may have the same.
    id: String,
    name: String,
}

impl Port {
    /// The name without the numbers that Linux writes behind it, which are others each time.
    fn says(&self) -> &str {
        let is_a_number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        let numbers = self.name.rsplit_once(' ');
        let is_one = |numbers: &str| {
            let two = numbers.split_once(':');
            two.is_some_and(|(a, b)| is_a_number(a) && is_a_number(b))
        };
        match numbers {
            Some((name, numbers)) if is_one(numbers) => name,
            _ => &self.name,
        }
    }

    /// The name of the box alone, which Linux writes before that of the port.
    fn of_the_box(&self) -> &str {
        self.says()
            .split_once(':')
            .map_or(self.says(), |(name, _)| name)
    }

    /// Whether a program means it by this name.
    fn is_called(&self, name: &str) -> bool {
        [self.name.as_str(), self.says(), self.of_the_box()].contains(&name)
    }

    /// Whether it is one that a program means without a name.
    fn is_an_instrument(&self) -> bool {
        ![OURS, THROUGH].contains(&self.of_the_box())
    }
}

/// Those that a program means, by this name or all of them; the error says that there is none.
fn meant(there: Vec<Port>, named: Option<&str>) -> Result<Vec<Port>, String> {
    let is_meant = |port: &&Port| match named {
        Some(name) => port.is_called(name),
        None => port.is_an_instrument(),
    };
    let meant: Vec<Port> = there.iter().filter(is_meant).cloned().collect();
    if !meant.is_empty() {
        return Ok(meant);
    }
    let mut names: Vec<String> = there
        .iter()
        .filter(|port| port.is_an_instrument())
        .map(|port| format!("{:?}", port.says()))
        .collect();
    names.dedup();
    Err(match (named, names.is_empty()) {
        (Some(_), false) => format!("there is none of this name, but {}", names.join(", ")),
        _ => NONE.to_string(),
    })
}

/// What a computer has of devices that are played on.
trait Desk {
    /// Closes the device when it is dropped.
    type Link;

    fn there(&self) -> Result<Vec<Port>, String>;

    /// Listens to this one, whose messages come `from` this number from now on.
    fn listens(&self, to: &Port, from: u32, hears: Sender<Midi>) -> Result<Self::Link, String>;
}

/// The instruments that are open, as the thread that looks for them has them.
struct Open<D: Desk> {
    desk: D,
    named: Option<String>,
    hears: Sender<Midi>,
    /// Each with its number.
    links: Vec<(Port, u32, D::Link)>,
    /// How many there were so far.
    count: u32,
    /// Why one of them cannot be opened, by what it is known by.
    refused: HashMap<String, String>,
}

impl<D: Desk> Open<D> {
    fn of(desk: D, named: Option<String>, hears: Sender<Midi>) -> Open<D> {
        Open {
            desk,
            named,
            hears,
            links: Vec::new(),
            count: 0,
            refused: HashMap::new(),
        }
    }

    /// Opens those that have come and closes those that have gone, and if so, also tries again those that could not be
    /// opened; the error says why there is none.
    fn looks(&mut self, tries_again: bool) -> Result<(), String> {
        let there = self
            .desk
            .there()
            .and_then(|there| meant(there, self.named.as_deref()));
        let (there, problem) = match there {
            Ok(there) => (there, None),
            Err(problem) => (Vec::new(), Some(problem)),
        };
        let ids: HashSet<&str> = there.iter().map(|port| port.id.as_str()).collect();
        self.refused.retain(|id, _| ids.contains(id.as_str()));
        for (_, from, link) in self
            .links
            .extract_if(.., |(port, ..)| !ids.contains(port.id.as_str()))
        {
            // What it said last stands before that it is gone.
            drop(link);
            let _ = self.hears.send(Midi::Gone { from });
        }
        for port in &there {
            let is_open = self.links.iter().any(|(open, ..)| open.id == port.id);
            if is_open || !tries_again && self.refused.contains_key(&port.id) {
                continue;
            }
            let from = self.count;
            match self.desk.listens(port, from, self.hears.clone()) {
                Ok(link) => {
                    self.count += 1;
                    self.refused.remove(&port.id);
                    self.links.push((port.clone(), from, link));
                }
                Err(problem) => {
                    let problem = format!("{}: {problem}", port.says());
                    self.refused.insert(port.id.clone(), problem);
                }
            }
        }
        if !self.links.is_empty() {
            return Ok(());
        }
        let refused = there.iter().find_map(|port| self.refused.get(&port.id));
        Err(problem
            .or(refused.cloned())
            .unwrap_or_else(|| NONE.to_string()))
    }

    /// Which ones are open, and why others are not.
    fn says(&self) -> String {
        let names: Vec<&str> = self.links.iter().map(|(port, ..)| port.says()).collect();
        let mut refused: Vec<&str> = self.refused.values().map(String::as_str).collect();
        refused.sort_unstable();
        [vec![names.join(", ").as_str()], refused]
            .concat()
            .join("; ")
    }
}

/// One that listens to a device: under which number, and where to.
struct Ear {
    from: u32,
    hears: Sender<Midi>,
}

type Ears = Arc<Mutex<Vec<Arc<Ear>>>>;

/// A device that is open.
struct Shared<L> {
    ears: Ears,
    /// Closes it when this is dropped.
    _link: Mutex<L>,
}

/// The devices that are open, each by what it is known by. With Windows a device belongs to whoever has opened it first,
/// so all that listen to one in this program share it.
struct Common<L>(Mutex<Vec<(String, Weak<Shared<L>>)>>);

/// The last one that is dropped closes the device.
struct Listener<'c, L> {
    ear: Arc<Ear>,
    to: Option<Arc<Shared<L>>>,
    among: &'c Common<L>,
}

impl<L> Common<L> {
    /// Listens to the device that is known by this, and opens it if nobody listens to it yet.
    fn listens(
        &self,
        id: &str,
        ear: Ear,
        opens: impl FnOnce(Ears) -> Result<L, String>,
    ) -> Result<Listener<'_, L>, String> {
        let ear = Arc::new(ear);
        let mut open = locked(&self.0);
        open.retain(|(_, of)| of.strong_count() > 0);
        let is_it = |of: &&(String, Weak<Shared<L>>)| of.0 == id;
        let to = match open.iter().find(is_it).and_then(|(_, of)| of.upgrade()) {
            Some(to) => {
                locked(&to.ears).push(Arc::clone(&ear));
                to
            }
            None => {
                let ears = Arc::new(Mutex::new(vec![Arc::clone(&ear)]));
                let link = Mutex::new(opens(Arc::clone(&ears))?);
                let to = Arc::new(Shared { ears, _link: link });
                open.push((id.to_string(), Arc::downgrade(&to)));
                to
            }
        };
        Ok(Listener {
            ear,
            to: Some(to),
            among: self,
        })
    }
}

impl<L> Drop for Listener<'_, L> {
    fn drop(&mut self) {
        // Nobody opens the device again before it is closed.
        let _open = locked(&self.among.0);
        if let Some(to) = self.to.take() {
            locked(&to.ears).retain(|ear| !Arc::ptr_eq(ear, &self.ear));
        }
    }
}

/// All of them hear this.
fn all_hear(ears: &Ears, bytes: [u8; 3]) {
    for Ear { from, hears } in locked(ears).iter().map(|ear| &**ear) {
        // Who does not listen any more is about to go.
        let _ = hears.send(Midi::Message { from: *from, bytes });
    }
}

static OPEN: Common<MidiInputConnection<()>> = Common(Mutex::new(Vec::new()));

/// The devices of this computer.
struct Computer(MidiInput);

impl Computer {
    fn new() -> Result<Computer, String> {
        is_there()?;
        let input = MidiInput::new(OURS).map_err(|problem| problem.to_string())?;
        Ok(Computer(input))
    }
}

impl Desk for Computer {
    type Link = Listener<'static, MidiInputConnection<()>>;

    fn there(&self) -> Result<Vec<Port>, String> {
        let ports = self.0.ports().into_iter().filter_map(|port| {
            Some(Port {
                id: port.id(),
                name: self.0.port_name(&port).ok()?,
            })
        });
        Ok(ports.collect())
    }

    fn listens(&self, to: &Port, from: u32, hears: Sender<Midi>) -> Result<Self::Link, String> {
        OPEN.listens(&to.id, Ear { from, hears }, |ears| {
            // One of them has one device.
            let mut input = MidiInput::new(OURS).map_err(|problem| problem.to_string())?;
            input.ignore(Ignore::All);
            let port = input.find_port_by_id(&to.id).ok_or("it is gone")?;
            let hears = move |_: u64, message: &[u8], (): &mut ()| {
                if let Ok(bytes) = message.try_into() {
                    all_hear(&ears, bytes);
                }
            };
            let link = input.connect(&port, OURS, hears, ());
            link.map_err(|problem| refusal(problem.kind()))
        })
    }
}

/// Why a device cannot be opened, for a person.
fn refusal(kind: ConnectErrorKind) -> String {
    match kind {
        // On Windows a device belongs to one program.
        ConnectErrorKind::Other(problem) if problem.contains("MMSYSERR_ALLOCATED") => {
            "another program has it".to_string()
        }
        kind => kind.to_string(),
    }
}

/// Whether the system knows MIDI at all.
fn is_there() -> Result<(), String> {
    match cfg!(target_os = "linux") && !std::path::Path::new(SEQUENCER).exists() {
        true => Err(format!("{NONE}: {SEQUENCER} is missing")),
        false => Ok(()),
    }
}

/// The instruments that a `MidiIn` stands for.
struct Played {
    says: Arc<Mutex<String>>,
    heard: Receiver<Midi>,
    problem: Problem,
    /// The thread ends when this is dropped.
    closes: Option<Sender<()>>,
    held: Held,
}

/// Opens the instrument of this name, or all.
pub(crate) fn is_played_on(named: Option<&str>) -> Result<Box<dyn Instruments>, String> {
    let named = named.map(str::to_string);
    let (hears, heard) = channel();
    let (closes, over) = channel::<()>();
    let (problem, says) = (Problem::default(), Arc::<Mutex<String>>::default());
    let [first, now] = [(); 2].map(|()| Arc::clone(&says));
    let opens = move || {
        let mut open = Open::of(Computer::new()?, named, hears);
        open.looks(true)?;
        let says = open.says();
        locked(&first).clone_from(&says);
        Ok((open, says))
    };
    let goes_on = move |mut open: Open<Computer>| {
        let mut tried = Instant::now();
        while let Err(RecvTimeoutError::Timeout) = over.recv_timeout(LOOKS) {
            let tries_again = tried.elapsed() >= TRIES;
            if tries_again {
                tried = Instant::now();
            }
            open.looks(tries_again)?;
            *locked(&now) = open.says();
        }
        Ok(())
    };
    let (held, _) = Held::opens(opens, goes_on, &problem)?;
    Ok(Box::new(Played {
        says,
        heard,
        problem,
        closes: Some(closes),
        held,
    }))
}

impl Instruments for Played {
    fn says(&self) -> String {
        locked(&self.says).clone()
    }

    fn hears(&mut self) -> Vec<Midi> {
        self.heard.try_iter().take(AT_ONCE).collect()
    }

    fn problem(&mut self) -> Option<String> {
        locked(&self.problem).take()
    }
}

impl Drop for Played {
    fn drop(&mut self) {
        self.closes = None;
        self.held.waits();
    }
}

/// A device that takes MIDI.
struct Voices {
    says: String,
    /// The thread ends when this is dropped, once it has sent what came before.
    sends: Option<Sender<[u8; 3]>>,
    problem: Problem,
    held: Held,
}

/// Opens the device of this name that takes MIDI.
pub(crate) fn plays_on(name: &str) -> Result<Box<dyn Synth>, String> {
    let name = name.to_string();
    let (sends, sent) = channel::<[u8; 3]>();
    let problem = Problem::default();
    let opens = move || {
        is_there()?;
        let [looks, output] = [(); 2].map(|()| MidiOutput::new(OURS));
        let looks = looks.map_err(|problem| problem.to_string())?;
        let output = output.map_err(|problem| problem.to_string())?;
        let port = meant(outputs(&looks), Some(&name))?.swap_remove(0);
        let to = output.find_port_by_id(&port.id).ok_or("it is gone")?;
        let link = output.connect(&to, OURS);
        let link = link.map_err(|problem| refusal(problem.kind()))?;
        let says = port.says().to_string();
        Ok(((looks, port, link), says))
    };
    let goes_on = move |(looks, port, link)| passes_on(&looks, &port, link, &sent);
    let (held, says) = Held::opens(opens, goes_on, &problem)?;
    Ok(Box::new(Voices {
        says,
        sends: Some(sends),
        problem,
        held,
    }))
}

fn outputs(of: &MidiOutput) -> Vec<Port> {
    let ports = of.ports().into_iter().filter_map(|port| {
        Some(Port {
            id: port.id(),
            name: of.port_name(&port).ok()?,
        })
    });
    ports.collect()
}

/// Sends what comes until nobody has anything more to send; the error says why that is not possible any more.
fn passes_on(
    looks: &MidiOutput,
    port: &Port,
    mut link: MidiOutputConnection,
    sent: &Receiver<[u8; 3]>,
) -> Result<(), String> {
    let mut looked = Instant::now();
    loop {
        match sent.recv_timeout(LOOKS.saturating_sub(looked.elapsed())) {
            Ok(bytes) => link.send(&bytes).map_err(|problem| problem.to_string())?,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
        if looked.elapsed() >= LOOKS {
            looked = Instant::now();
            if !outputs(looks).iter().any(|of| of.id == port.id) {
                return Err("it is gone".to_string());
            }
        }
    }
}

impl Synth for Voices {
    fn says(&self) -> String {
        self.says.clone()
    }

    fn sends(&mut self, bytes: [u8; 3]) {
        if let Some(sends) = &self.sends {
            // Where the thread has ended, the device is gone, and that is told.
            let _ = sends.send(bytes);
        }
    }

    fn problem(&mut self) -> Option<String> {
        locked(&self.problem).take()
    }
}

impl Drop for Voices {
    fn drop(&mut self) {
        self.sends = None;
        self.held.waits();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn port(id: &str, name: &str) -> Port {
        Port {
            id: id.to_string(),
            name: name.to_string(),
        }
    }

    /// A desk on which stands what the test puts there. One whose name ends in a `!` belongs to another program.
    #[derive(Clone, Default)]
    struct Table(Rc<RefCell<Vec<Port>>>);

    impl Desk for Table {
        type Link = ();

        fn there(&self) -> Result<Vec<Port>, String> {
            Ok(self.0.borrow().clone())
        }

        fn listens(&self, to: &Port, from: u32, hears: Sender<Midi>) -> Result<(), String> {
            if to.name.ends_with('!') {
                return Err("another program has it".to_string());
            }
            let bytes = [0x90, to.name.len() as u8, 1];
            hears.send(Midi::Message { from, bytes }).unwrap();
            Ok(())
        }
    }

    /// DEVICE-26: without a name all instruments count, and it is there as long as one of them is.
    #[test]
    fn it_is_there_as_long_as_one_is() {
        let table = Table::default();
        let (hears, heard) = channel();
        let mut open = Open::of(table.clone(), None, hears);
        let mut now = |ports: &[(&str, &str)]| {
            *table.0.borrow_mut() = ports.iter().map(|(id, name)| port(id, name)).collect();
            let looks = open.looks(false);
            (
                looks.err(),
                open.says(),
                heard.try_iter().collect::<Vec<_>>(),
            )
        };
        let begins = |from, name: &str| Midi::Message {
            from,
            bytes: [0x90, name.len() as u8, 1],
        };
        let none = Some(NONE.to_string());
        assert_eq!(now(&[]), (none.clone(), String::new(), Vec::new()));
        let one = ("20:0", "Keystation:MIDI 1 20:0");
        let two = ("24:0", "nano 24:0");
        assert_eq!(
            now(&[one]),
            (
                None,
                "Keystation:MIDI 1".to_string(),
                vec![begins(0, one.1)]
            )
        );
        assert_eq!(now(&[one]).2, []);
        assert_eq!(
            now(&[one, two]),
            (
                None,
                "Keystation:MIDI 1, nano".to_string(),
                vec![begins(1, two.1)]
            )
        );
        assert_eq!(
            now(&[two]),
            (None, "nano".to_string(), vec![Midi::Gone { from: 0 }])
        );
        // One that comes back is another one.
        assert_eq!(now(&[one, two]).2, [begins(2, one.1)]);
        assert_eq!(now(&[]).0, none);
    }

    /// Neither what the engine opens itself nor what the system brings is an instrument, but by its name one can mean it.
    #[test]
    fn what_nobody_plays_on_is_no_instrument() {
        let there = || {
            vec![
                port("14:0", "Midi Through:Midi Through Port-0 14:0"),
                port("128:0", "fugator:fugator 128:0"),
                port("20:0", "K3:K3 MIDI 1 20:0"),
                port("20:1", "K3:K3 MIDI 2 20:1"),
            ]
        };
        let ids = |named: Option<&str>| {
            let meant = meant(there(), named).map(|ports| ports.into_iter().map(|port| port.id));
            meant.map(Iterator::collect::<Vec<_>>)
        };
        assert_eq!(ids(None).unwrap(), ["20:0", "20:1"]);
        assert_eq!(ids(Some("K3")).unwrap(), ["20:0", "20:1"]);
        assert_eq!(ids(Some("K3:K3 MIDI 2")).unwrap(), ["20:1"]);
        assert_eq!(ids(Some("Midi Through")).unwrap(), ["14:0"]);
        assert_eq!(
            ids(Some("K")).unwrap_err(),
            r#"there is none of this name, but "K3:K3 MIDI 1", "K3:K3 MIDI 2""#
        );
    }

    /// A `MidiIn` and a desk can listen to one device, which with Windows can be open only once: all of them hear it, and
    /// it closes with the last.
    #[test]
    fn a_device_is_open_once_for_all_that_listen() {
        struct Link<'t>(&'t AtomicUsize);
        impl Drop for Link<'_> {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::Relaxed);
            }
        }
        let (common, is_open) = (Common(Mutex::default()), AtomicUsize::new(0));
        let device = Mutex::new(Ears::default());
        let listens = |id: &str, from: u32| {
            let (hears, heard) = channel();
            let listener = common.listens(id, Ear { from, hears }, |ears| {
                assert_eq!(is_open.fetch_add(1, Ordering::Relaxed), 0);
                *locked(&device) = ears;
                Ok(Link(&is_open))
            });
            (listener.unwrap(), heard)
        };
        let plays = |note: u8| all_hear(&locked(&device), [0x90, note, 1]);
        let heard = |of: &Receiver<Midi>| of.try_iter().collect::<Vec<_>>();
        let note = |from, note| Midi::Message {
            from,
            bytes: [0x90, note, 1],
        };
        let (first, first_heard) = listens("1", 0);
        let (second, second_heard) = listens("1", 7);
        plays(60);
        assert_eq!(heard(&first_heard), [note(0, 60)]);
        assert_eq!(heard(&second_heard), [note(7, 60)]);
        drop(first);
        plays(61);
        assert_eq!(heard(&first_heard), []);
        assert_eq!(heard(&second_heard), [note(7, 61)]);
        assert_eq!(is_open.load(Ordering::Relaxed), 1);
        drop(second);
        assert_eq!(is_open.load(Ordering::Relaxed), 0);
        // The next one opens it again.
        let (_third, third_heard) = listens("1", 2);
        plays(62);
        assert_eq!(heard(&third_heard), [note(2, 62)]);
        let refused = common.listens(
            "2",
            Ear {
                from: 0,
                hears: channel().0,
            },
            |_| Err("no".to_string()),
        );
        assert_eq!(refused.err().as_deref(), Some("no"));
    }

    /// One that another program has does not keep the others from being heard, and is tried again.
    #[test]
    fn one_that_is_refused_leaves_the_others() {
        let table = Table::default();
        let (hears, heard) = channel();
        let mut open = Open::of(table.clone(), None, hears);
        *table.0.borrow_mut() = vec![port("1", "K3!")];
        let refused = "K3!: another program has it";
        assert_eq!(open.looks(true).unwrap_err(), refused);
        assert_eq!(open.looks(false).unwrap_err(), refused);
        *table.0.borrow_mut() = vec![port("1", "K3!"), port("2", "nano")];
        open.looks(true).unwrap();
        assert_eq!(open.says(), format!("nano; {refused}"));
        *table.0.borrow_mut() = vec![port("1", "K3"), port("2", "nano")];
        open.looks(false).unwrap();
        assert_eq!(open.says(), format!("nano; {refused}"));
        open.looks(true).unwrap();
        assert_eq!(open.says(), "nano, K3");
        assert_eq!(heard.try_iter().count(), 2);
    }
}
