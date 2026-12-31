//! The devices for MIDI of this computer. They come and go while a program plays, and the system says nothing of that, so
//! a thread looks for them again and again.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use fugator::media::{Instruments, Midi, NOTICED, Synth};
use fugator::named::Named;
use midir::{
    ConnectErrorKind, Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection,
};

use crate::held::{Held, Problem};
use crate::{first, locked};

/// How the engine is called where other programs see it.
const OURS: &str = "fugator";
/// How often a thread looks which devices are there. One that comes back can be known by the same as before, so that it
/// has to look while it is away; and with USB that is longer, as a plug has to be in for a tenth of a second before the
/// system asks what it is (USB 2.0, section 7.1.7.3).
const LOOKS: Duration = Duration::from_millis(100);
// The list of the system takes a while, too.
const _: () = assert!(LOOKS.as_millis() * 2 <= NOTICED.as_millis());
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

    /// Whether it is one that a program means without a name.
    fn is_an_instrument(&self) -> bool {
        ![OURS, THROUGH].contains(&self.of_the_box())
    }
}

/// Those that a program means, or all on which someone plays; the error says that there is none.
fn meant(there: &[Port], named: Option<&Named>) -> Result<Vec<Port>, String> {
    let instruments: Vec<&Port> = there
        .iter()
        .filter(|port| port.is_an_instrument())
        .collect();
    let meant: Vec<&Port> = match named {
        None => instruments.clone(),
        Some(named) => {
            let names: Vec<&str> = there.iter().map(|port| port.name.as_str()).collect();
            named.among(&names).into_iter().map(|k| &there[k]).collect()
        }
    };
    match named {
        _ if !meant.is_empty() => Ok(meant.into_iter().cloned().collect()),
        Some(named @ Named::Number(_)) if !there.is_empty() => {
            Err(named.is_none_of(there.iter().map(|port| port.says())))
        }
        Some(named) if !instruments.is_empty() => {
            Err(named.is_none_of(instruments.iter().map(|port| port.says())))
        }
        _ => Err(NONE.to_string()),
    }
}

/// What a computer has of devices that are played on.
trait Desk {
    type Link: Link;

    fn there(&self) -> Result<Vec<Port>, String>;

    /// Listens to this one, whose messages come `from` this number from now on.
    fn listens(&self, to: &Port, from: u32, hears: Sender<Midi>) -> Result<Self::Link, String>;
}

/// A device to which one listens. It closes when this is dropped, or when the last one is that listens to it.
trait Link {
    /// Whether someone else that listens to it has seen that it is away: nothing comes from it any more, also when it is
    /// back.
    fn is_away(&self) -> bool;

    /// It is away. From now on nothing comes from it.
    fn goes_away(&self);
}

/// The instruments that are open, as the thread that looks for them has them.
struct Open<D: Desk> {
    desk: D,
    named: Option<Named>,
    hears: Sender<Midi>,
    /// Each with its number.
    links: Vec<(Port, u32, D::Link)>,
    /// How many there were so far.
    count: u32,
    /// Why one of them cannot be opened, by what it is known by.
    refused: HashMap<String, String>,
}

impl<D: Desk> Open<D> {
    fn of(desk: D, named: Option<Named>, hears: Sender<Midi>) -> Open<D> {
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
            .and_then(|there| meant(&there, self.named.as_ref()));
        let (there, problem) = match there {
            Ok(there) => (there, None),
            Err(problem) => (Vec::new(), Some(problem)),
        };
        let ids: HashSet<&str> = there.iter().map(|port| port.id.as_str()).collect();
        self.refused.retain(|id, _| ids.contains(id.as_str()));
        for (_, from, link) in self.links.extract_if(.., |(port, _, link)| {
            !ids.contains(port.id.as_str()) || link.is_away()
        }) {
            // What it said last stands before that it is gone, and for that nobody waits until it is closed.
            link.goes_away();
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

/// Those that listen to a device; none once it is away.
type Ears = Arc<Mutex<Vec<Arc<Ear>>>>;

/// A device to which several can listen.
struct Shared<L> {
    ears: Ears,
    /// Closes it when this is dropped. Whoever opens or closes it holds the lock for so long, and nobody waits for that
    /// who listens only to other devices.
    link: Mutex<Option<L>>,
}

/// The devices to which someone listens, each by what it is known by. With Windows a device belongs to whoever has
/// opened it first, so all that listen to one in this program share it.
struct Common<L>(Mutex<Vec<(String, Weak<Shared<L>>)>>);

/// The last one that is dropped closes the device.
struct Listener<L> {
    ear: Arc<Ear>,
    to: Arc<Shared<L>>,
}

impl<L> Common<L> {
    /// Listens to the device that is known by this, and opens it if nobody listens to it yet.
    fn listens(
        &self,
        id: &str,
        ear: Ear,
        opens: impl FnOnce(Ears) -> Result<L, String>,
    ) -> Result<Listener<L>, String> {
        let listener = Listener {
            ear: Arc::new(ear),
            to: self.device(id),
        };
        let mut link = locked(&listener.to.link);
        let is_first = {
            let mut ears = locked(&listener.to.ears);
            ears.push(Arc::clone(&listener.ear));
            ears.len() == 1
        };
        if is_first || link.is_none() {
            // One that was away and that nobody has closed yet.
            *link = None;
            *link = Some(opens(Arc::clone(&listener.to.ears))?);
        }
        drop(link);
        Ok(listener)
    }

    fn device(&self, id: &str) -> Arc<Shared<L>> {
        let mut all = locked(&self.0);
        all.retain(|(_, of)| of.strong_count() > 0);
        let there = all.iter().find(|(of, _)| of == id);
        there.and_then(|(_, of)| of.upgrade()).unwrap_or_else(|| {
            let new = Arc::new(Shared {
                ears: Ears::default(),
                link: Mutex::new(None),
            });
            all.push((id.to_string(), Arc::downgrade(&new)));
            new
        })
    }
}

impl<L> Link for Listener<L> {
    fn is_away(&self) -> bool {
        !locked(&self.to.ears)
            .iter()
            .any(|ear| Arc::ptr_eq(ear, &self.ear))
    }

    fn goes_away(&self) {
        let mut ears = locked(&self.to.ears);
        // Where this one is not among them, someone else has said so, and it may have come back since.
        if ears.iter().any(|ear| Arc::ptr_eq(ear, &self.ear)) {
            ears.clear();
        }
    }
}

impl<L> Drop for Listener<L> {
    fn drop(&mut self) {
        locked(&self.to.ears).retain(|ear| !Arc::ptr_eq(ear, &self.ear));
        let mut link = locked(&self.to.link);
        if locked(&self.to.ears).is_empty() {
            *link = None;
        }
    }
}

/// What a message says that has come from one of this number; none for one that nobody needs.
fn read(message: &[u8], from: u32, at: Instant) -> Option<Midi> {
    match *message {
        [0xF1, says] => Some(Midi::Quarter { from, says, at }),
        // For all devices or for this one, a whole time at once (MIDI Time Code, RP-004/008).
        [0xF0, 0x7F, _, 1, 1, hours, minutes, seconds, picture, 0xF7] => {
            let says = [hours, minutes, seconds, picture];
            Some(Midi::Whole { from, says, at })
        }
        [0xF0, ..] => None,
        [a, b, c] => {
            let bytes = [a, b, c];
            Some(Midi::Message { from, bytes })
        }
        _ => None,
    }
}

/// All of them hear this.
fn all_hear(ears: &Ears, message: &[u8]) {
    let now = Instant::now();
    for Ear { from, hears } in locked(ears).iter().map(|ear| &**ear) {
        if let Some(says) = read(message, *from, now) {
            // Who does not listen any more is about to go.
            let _ = hears.send(says);
        }
    }
}

static OPEN: Common<MidiInputConnection<()>> = Common(Mutex::new(Vec::new()));

/// The devices of this computer.
struct Computer {
    input: MidiInput,
    with_times: bool,
}

impl Computer {
    fn new(with_times: bool) -> Result<Computer, String> {
        is_there()?;
        let input = MidiInput::new(OURS).map_err(|problem| problem.to_string())?;
        Ok(Computer { input, with_times })
    }
}

impl Desk for Computer {
    type Link = Listener<MidiInputConnection<()>>;

    fn there(&self) -> Result<Vec<Port>, String> {
        let ports = self.input.ports().into_iter().filter_map(|port| {
            Some(Port {
                id: port.id(),
                name: self.input.port_name(&port).ok()?,
            })
        });
        Ok(ports.collect())
    }

    fn listens(&self, to: &Port, from: u32, hears: Sender<Midi>) -> Result<Self::Link, String> {
        // A whole time is a message of any length, and where such a one breaks off, nothing more comes on Linux until the end
        // of the next. So there who needs none listens for himself, and elsewhere a device may be open only once.
        let ignores = match cfg!(target_os = "linux") && !self.with_times {
            true => Ignore::All,
            false => Ignore::ActiveSense,
        };
        let id = match ignores {
            Ignore::All => format!("{} without times", to.id),
            _ => to.id.clone(),
        };
        OPEN.listens(&id, Ear { from, hears }, |ears| {
            // One of them has one device.
            let mut input = MidiInput::new(OURS).map_err(|problem| problem.to_string())?;
            input.ignore(ignores);
            let port = input.find_port_by_id(&to.id).ok_or("it is gone")?;
            let hears = move |_: u64, message: &[u8], (): &mut ()| all_hear(&ears, message);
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

/// Opens the instruments that a program means, or all, for one that listens for a timecode or not.
pub(crate) fn is_played_on(
    named: Option<&Named>,
    with_times: bool,
) -> Result<Box<dyn Instruments>, String> {
    let named = named.cloned();
    let (hears, heard) = channel();
    let (closes, over) = channel::<()>();
    let (problem, says) = (Problem::default(), Arc::<Mutex<String>>::default());
    let [first, now] = [(); 2].map(|()| Arc::clone(&says));
    let opens = move || {
        let mut open = Open::of(Computer::new(with_times)?, named, hears);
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

/// Opens the first device that takes MIDI of those that a program means.
pub(crate) fn plays_on(named: &Named) -> Result<Box<dyn Synth>, String> {
    let named = named.clone();
    let (sends, sent) = channel::<[u8; 3]>();
    let problem = Problem::default();
    let opens = move || {
        is_there()?;
        let output = || MidiOutput::new(OURS).map_err(|problem| problem.to_string());
        let looks = output()?;
        let (port, link) = first(&meant(&outputs(&looks), Some(&named))?, |port| {
            let output = output()?;
            let to = output.find_port_by_id(&port.id).ok_or("it is gone")?;
            let link = output.connect(&to, OURS);
            let link = link.map_err(|problem| refusal(problem.kind()))?;
            Ok((port.clone(), link))
        })?;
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
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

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

    impl Link for () {
        fn is_away(&self) -> bool {
            false
        }

        fn goes_away(&self) {}
    }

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
            [
                port("14:0", "Midi Through:Midi Through Port-0 14:0"),
                port("20:0", "K3:K3 MIDI 1 20:0"),
                port("20:1", "K3:K3 MIDI 2 20:1"),
                port("128:0", "fugator:fugator 128:0"),
            ]
        };
        let ids = |named: Option<Named>| {
            let meant = meant(&there(), named.as_ref());
            meant.map(|ports| ports.into_iter().map(|port| port.id).collect::<Vec<_>>())
        };
        let by = |name: &str| Some(Named::By(name.to_string()));
        assert_eq!(ids(None).unwrap(), ["20:0", "20:1"]);
        assert_eq!(ids(by("K3")).unwrap(), ["20:0", "20:1"]);
        assert_eq!(ids(by("K3:K3 MIDI 2")).unwrap(), ["20:1"]);
        assert_eq!(ids(by("Midi Through")).unwrap(), ["14:0"]);
        assert_eq!(ids(Some(Named::Number(Some(2)))).unwrap(), ["20:1"]);
        assert_eq!(
            ids(by("k3")).unwrap_err(),
            r#"there is none of this name, but "K3:K3 MIDI 1", "K3:K3 MIDI 2""#
        );
        let all = ids(Some(Named::Number(Some(4)))).unwrap_err();
        assert!(
            all.contains(r#"0 "Midi Through:Midi Through Port-0", 1 "K3:K3 MIDI 1""#),
            "{all}"
        );
    }

    /// A device that can be open only once, as with Windows, and what is played on it.
    #[derive(Default)]
    struct Single {
        is_open: Arc<AtomicBool>,
        /// How often it was opened.
        opened: AtomicU32,
        ears: Mutex<Ears>,
    }

    /// It is open as long as this is there.
    struct Connection(Arc<AtomicBool>);

    impl Drop for Connection {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Relaxed);
        }
    }

    impl Single {
        fn opens(&self, ears: Ears) -> Result<Connection, String> {
            if self.is_open.swap(true, Ordering::Relaxed) {
                return Err("another program has it".to_string());
            }
            self.opened.fetch_add(1, Ordering::Relaxed);
            *locked(&self.ears) = ears;
            Ok(Connection(Arc::clone(&self.is_open)))
        }

        fn plays(&self, note: u8) {
            all_hear(&locked(&self.ears), &[0x90, note, 1]);
        }
    }

    fn note(from: u32, note: u8) -> Midi {
        let bytes = [0x90, note, 1];
        Midi::Message { from, bytes }
    }

    fn heard(of: &Receiver<Midi>) -> Vec<Midi> {
        of.try_iter().collect()
    }

    /// A `MidiIn` and a `Bindings` can listen to one device: all of them hear it, and it closes with the last.
    #[test]
    fn a_device_is_open_once_for_all_that_listen() {
        let (common, single) = (Common(Mutex::default()), Single::default());
        let listens = |from: u32| {
            let (hears, heard) = channel();
            let listener = common.listens("1", Ear { from, hears }, |ears| single.opens(ears));
            (listener, heard)
        };
        let (first, first_hears) = listens(0);
        let (second, second_hears) = listens(7);
        assert!(first.is_ok() && second.is_ok());
        single.plays(60);
        assert_eq!(heard(&first_hears), [note(0, 60)]);
        assert_eq!(heard(&second_hears), [note(7, 60)]);
        drop(first);
        single.plays(61);
        assert_eq!(heard(&first_hears), []);
        assert_eq!(heard(&second_hears), [note(7, 61)]);
        assert!(single.is_open.load(Ordering::Relaxed));
        drop(second);
        assert!(!single.is_open.load(Ordering::Relaxed));
        // One that was away is opened anew, also while someone still has what he listened to.
        let (before, before_hears) = listens(3);
        before.as_ref().unwrap().goes_away();
        let opened = single.opened.load(Ordering::Relaxed);
        let (after, after_hears) = listens(4);
        assert_eq!(single.opened.load(Ordering::Relaxed), opened + 1);
        assert!(before.unwrap().is_away() && !after.as_ref().unwrap().is_away());
        single.plays(63);
        assert_eq!(heard(&before_hears), []);
        assert_eq!(heard(&after_hears), [note(4, 63)]);
        drop(after);
        // One that could not be opened can be later.
        let other = single.opens(Ears::default());
        assert!(listens(1).0.is_err());
        drop(other);
        let (third, third_hears) = listens(2);
        assert!(third.is_ok());
        single.plays(62);
        assert_eq!(heard(&third_hears), [note(2, 62)]);
    }

    /// Of all that an instrument sends, notes, controls and timecode count.
    #[test]
    fn a_timecode_is_heard_beside_the_notes() {
        let at = Instant::now();
        let heard = |message: &[u8]| read(message, 3, at);
        assert_eq!(heard(&[0x90, 60, 1]), Some(note(3, 60)));
        let (from, says) = (3, 0x17);
        assert_eq!(heard(&[0xF1, says]), Some(Midi::Quarter { from, says, at }));
        let says = [97, 2, 3, 4];
        let whole = [0xF0, 0x7F, 0x7F, 1, 1, 97, 2, 3, 4, 0xF7];
        assert_eq!(heard(&whole), Some(Midi::Whole { from, says, at }));
        for other in [
            &[0xF8][..],
            &[0xFE],
            &[0xF0, 1, 0xF7],
            &whole[..9],
            &[0xC0, 5],
            &[],
        ] {
            assert_eq!(heard(other), None);
        }
    }

    /// A device whose driver does not answer keeps nobody from another one.
    #[test]
    fn a_device_that_hangs_holds_up_no_other_one() {
        let common = Common(Mutex::default());
        let ear = || Ear {
            from: 0,
            hears: channel().0,
        };
        let open = common.listens("1", ear(), |_| Ok(())).ok();
        let (hangs, is_hanging) = channel();
        let (answers, answer) = channel::<()>();
        std::thread::scope(|scope| {
            let hanging = scope.spawn(|| {
                let opened = common.listens("2", ear(), move |_| {
                    hangs.send(()).unwrap();
                    let answer = answer.recv_timeout(Duration::from_secs(20));
                    answer.map_err(|_| "the others waited for it".to_string())
                });
                opened.err()
            });
            is_hanging.recv().unwrap();
            drop(open);
            assert!(common.listens("1", ear(), |_| Ok(())).is_ok());
            assert!(common.listens("3", ear(), |_| Ok(())).is_ok());
            answers.send(()).unwrap();
            assert_eq!(hanging.join().unwrap(), None);
        });
    }

    /// A desk with one device, which is there or not.
    #[derive(Clone)]
    struct One(Rc<(Common<Connection>, Single, RefCell<Vec<Port>>)>);

    impl Desk for One {
        type Link = Listener<Connection>;

        fn there(&self) -> Result<Vec<Port>, String> {
            Ok(self.0.2.borrow().clone())
        }

        fn listens(&self, to: &Port, from: u32, hears: Sender<Midi>) -> Result<Self::Link, String> {
            let (common, single, _) = &*self.0;
            common.listens(&to.id, Ear { from, hears }, |ears| single.opens(ears))
        }
    }

    /// Who has seen that a device was away hears it when it is back, and so does another one that has not looked in
    /// between, as soon as it looks.
    #[test]
    fn one_that_comes_back_is_heard_by_all() {
        let k3 = vec![port("1", "K3")];
        let desk = One(Rc::new((
            Common(Mutex::default()),
            Single::default(),
            RefCell::new(k3.clone()),
        )));
        let single = &desk.0.1;
        let [(mut first, first_hears), (mut second, second_hears)] = [(); 2].map(|()| {
            let (hears, heard) = channel();
            let mut open = Open::of(desk.clone(), None, hears);
            open.looks(true).unwrap();
            (open, heard)
        });
        desk.0.2.borrow_mut().clear();
        assert!(first.looks(false).is_err());
        assert_eq!(heard(&first_hears), [Midi::Gone { from: 0 }]);
        *desk.0.2.borrow_mut() = k3;
        first.looks(false).unwrap();
        single.plays(60);
        assert_eq!(heard(&first_hears), [note(1, 60)]);
        second.looks(false).unwrap();
        single.plays(61);
        assert_eq!(heard(&second_hears), [Midi::Gone { from: 0 }, note(1, 61)]);
        first.looks(false).unwrap();
        assert_eq!(heard(&first_hears), [note(1, 61)]);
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
