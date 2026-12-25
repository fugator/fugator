//! The devices of a program that plays which the engine opens itself: messages of OSC that come in or go out, and
//! light that goes out as sACN or Art-Net, all over UDP and IPv4; lines of text at a serial port; and the keyboard of a
//! window. What the others deliver only lines say.
//!
//! A device that cannot be opened is gone for the program (DEVICE-52) until a later attempt succeeds, and the
//! program goes on without it (DEVICE-60). Over a swap one stays open whose declaration opens the same
//! (DEVICE-54).

use std::collections::{BTreeMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

use crate::Value;
use crate::command::{State, Told, in_part};
use crate::dmx::{Levels, Protocol, Sender, Universe};
use crate::keys::{Ears, Held, Keyboard};
use crate::leaf::string_of;
use crate::message::written;
use crate::nodes::{ASKS, Nodes, Ports};
use crate::osc::{self, Argument, Message};
use crate::play::{Incoming, Peripheral, Sent};
use crate::serial::{Opening, Port};

/// How long the engine waits before it tries again to open a device.
const AGAIN: Duration = Duration::from_secs(1);
/// How many packets and how many bytes a device takes in within one tick of `show`; what is behind them waits
/// for the next, and a sender of more loses some, but does not hold up the program.
const PACKETS: usize = 1000;
const BYTES: usize = 1 << 17;
/// The longest packet that UDP carries.
const LONGEST: usize = 65_535;
/// What a system answers to a packet that is longer than it sends, which can be less than UDP carries: `EMSGSIZE`.
const TOO_LONG: i32 = if cfg!(windows) {
    10_040
} else if cfg!(target_vendor = "apple") {
    40
} else {
    90
};
/// Of how many addresses that no entry takes, or whose messages do not go out, the engine says so.
const MISSED: usize = 100;

/// The kinds that the engine does not open (#802). A `Pen` is none of them: its lines come from whoever has one.
const ONLY_LINES: [&str; 2] = ["Gpio", "AudioIn"];

/// The devices of a program that plays.
pub(crate) struct Network {
    begun: Instant,
    devices: Vec<Open>,
    /// Who takes light as Art-Net, as long as a device of the program goes to whoever does.
    nodes: Option<Nodes>,
    ports: Ports,
    ears: Ears,
    /// The device and the address of the messages that no entry took or that did not go out; without one, a packet
    /// that was no message.
    missed: HashSet<(String, Option<String>)>,
    /// The devices that went away with the tick of `show` that begins.
    gone: Vec<String>,
}

/// A device, open or not.
struct Open {
    of: Peripheral,
    /// What opens it, or why nothing does.
    plan: Result<Plan, String>,
    link: Option<Link>,
    /// When the next attempt is due.
    again: Duration,
    /// Whether the program takes it for open.
    is_there: bool,
    /// Whether it was told how it is; why it still cannot be opened is not told again.
    is_told: bool,
}

/// What a device is open through.
enum Link {
    Socket(UdpSocket),
    Port(Box<Port>),
    /// Nothing yet: a serial port takes a while to open.
    Opening(Opening),
    /// The keys that are held.
    Keys(Held),
}

/// How a device is opened.
enum Plan {
    /// Messages of OSC come in on this port.
    Osc(u16),
    /// Messages of OSC go out to there.
    Messages(SocketAddrV4),
    /// Light goes out to there. The packets are counted on when the device is opened again.
    Light(Box<Universe>, To),
    /// Lines of text come in and go out at the serial port of this name, so many bits a second.
    Serial(String, u32),
    /// What happens to the keys comes in from the window.
    Keys,
}

/// To whom light goes.
#[derive(Debug, PartialEq, Eq)]
enum To {
    /// To this address.
    This(SocketAddrV4),
    /// To the devices that answer that they take it (LIGHT-06); none as long as the first may still answer. With
    /// those of them that cannot be sent to: why, and when that was last so.
    Answering(
        Option<Vec<SocketAddrV4>>,
        BTreeMap<Ipv4Addr, (String, Duration)>,
    ),
}

impl To {
    fn all(&self) -> &[SocketAddrV4] {
        match self {
            To::This(to) => std::slice::from_ref(to),
            To::Answering(to, _) => to.as_deref().unwrap_or_default(),
        }
    }

    /// Whether what there is to say of it is different, now that a packet got away to one of the devices that
    /// answer, or did not. The others get theirs all the same.
    fn has_sent(
        &mut self,
        to: Ipv4Addr,
        result: io::Result<()>,
        now: Duration,
    ) -> io::Result<bool> {
        let To::Answering(_, problems) = self else {
            return result.map(|()| false);
        };
        Ok(match result {
            Ok(()) => {
                let is_over = problems.get(&to).is_some_and(|(_, at)| now >= *at + ASKS);
                is_over && problems.remove(&to).is_some()
            }
            Err(problem) => problems.insert(to, (problem.to_string(), now)).is_none(),
        })
    }
}

/// The number of a sender of light, which no other one has: as good as drawn by lot, and the bits that say so
/// stand where a UUID has them.
fn drawn() -> [u8; 16] {
    let [a, b] = [0, 1].map(|half| RandomState::new().hash_one(half).to_be_bytes());
    let mut id: [u8; 16] = std::array::from_fn(|k| if k < 8 { a[k] } else { b[k - 8] });
    id[6] = id[6] & 0x0F | 0x40;
    id[8] = id[8] & 0x3F | 0x80;
    id
}

impl Default for Network {
    fn default() -> Network {
        Network {
            begun: Instant::now(),
            devices: Vec::new(),
            nodes: None,
            ports: Ports {
                here: SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, Protocol::ArtNet.port()),
                there: Protocol::ArtNet.port(),
                only: None,
            },
            ears: Ears::default(),
            missed: HashSet::new(),
            gone: Vec::new(),
        }
    }
}

impl Network {
    /// The devices of a program that performs in a window with this keyboard, or without one.
    pub(crate) fn of(keyboard: Option<Keyboard>) -> Network {
        Network {
            ears: Ears::of(keyboard),
            ..Network::default()
        }
    }

    /// Opens the devices of a program, and closes those that it no longer has; waits at most so long for those that
    /// take a while. Says of each that has changed how it is.
    pub(crate) fn opens(&mut self, devices: &[Peripheral], patience: Duration) -> Vec<Told> {
        // What a program does not say enough of it does not have to read as one that is missing (W-HINWEIS-23).
        let has_keys = self.ears.are_there();
        let planned = |of: &Peripheral| Plan::of(of, has_keys).filter(|_| of.is_set_up);
        let mut before = std::mem::take(&mut self.devices);
        let names = before.iter().map(|open| &open.of.name);
        let closed = names.filter(|&name| {
            let mut devices = devices.iter();
            devices.all(|of| of.name != *name || planned(of).is_none())
        });
        let mut told: Vec<_> = closed.map(|name| is_now(name, State::Closed)).collect();
        before.retain(|open| devices.contains(&open.of));
        self.missed.clear();
        for of in devices {
            if let Some(stays) = before.iter().position(|open| open.of == *of) {
                self.devices.push(before.swap_remove(stays));
                continue;
            }
            let Some(plan) = planned(of) else {
                continue;
            };
            let mut open = Open {
                of: of.clone(),
                plan,
                link: None,
                again: Duration::ZERO,
                // Where the one before went away with this tick, the program has heard that of this one.
                is_there: !self.gone.contains(&of.name),
                is_told: false,
            };
            let state = open.opens(self.begun.elapsed(), &mut self.nodes, self.ports);
            told.extend(state.and_then(|state| open.tells(state)));
            self.devices.push(open);
        }
        let until = Instant::now() + patience;
        for open in self.devices.iter_mut().filter(|open| !open.is_told) {
            let state = open.is_opened(until.saturating_duration_since(Instant::now()));
            told.extend(state.and_then(|state| open.tells(state)));
        }
        if !self.devices.iter().any(Open::asks) {
            self.nodes = None;
        }
        told
    }

    /// What has come in since the last tick, and what there is to tell of the devices.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let now = self.begun.elapsed();
        let (mut incoming, mut told) = (Vec::new(), Vec::new());
        self.gone.clear();
        let lost = self
            .nodes
            .as_mut()
            .and_then(|nodes| nodes.goes_on(now).err());
        if lost.is_some() {
            self.nodes = None;
        }
        let mut links = self.devices.iter().map(|open| &open.link);
        let has_a_keyboard = links.any(|link| matches!(link, Some(Link::Keys(_))));
        let strokes = self.ears.hear(has_a_keyboard);
        for open in &mut self.devices {
            if open.link.is_some() && open.asks() {
                let state = match (&lost, &self.nodes) {
                    (Some(problem), _) => {
                        open.closes(now);
                        Some(State::Gone(problem.to_string()))
                    }
                    (None, nodes) => nodes
                        .as_ref()
                        .and_then(|of| open.goes_to_whom_answers(of, now)),
                };
                told.extend(state.map(|state| is_now(&open.of.name, state)));
            }
            while let Some(state) = open.is_opened(Duration::ZERO) {
                told.extend(open.tells(state));
            }
            // What came in while it was opened stands behind that it is there.
            incoming.extend(open.turns(&mut self.gone));
            let name = &open.of.name;
            let came = match (&mut open.link, &open.plan) {
                (Some(Link::Port(port)), _) => Some(port.lines().map(|(lines, reason)| {
                    let lines = lines.into_iter();
                    let lines = lines.map(|line| Incoming::Words(name.clone(), line));
                    (lines.collect(), reason.map(|reason| ("a line", reason)))
                })),
                (Some(Link::Socket(socket)), Ok(Plan::Osc(_))) => {
                    Some(packets(socket).map(|(messages, others)| {
                        let messages = messages.into_iter();
                        let messages = messages.map(|of| Incoming::Message(name.clone(), of));
                        let other = ("a packet", "it is no message of OSC");
                        (messages.collect::<Vec<_>>(), (others > 0).then_some(other))
                    }))
                }
                (Some(Link::Keys(held)), _) => {
                    let come = strokes.iter().flat_map(|stroke| held.hears(name, stroke));
                    Some(Ok((come.collect(), None)))
                }
                _ => None,
            };
            match came {
                Some(Ok((come, other))) => {
                    incoming.extend(come);
                    let is_new = other.is_some() && self.missed.insert((name.clone(), None));
                    let missed = other.filter(|_| is_new);
                    told.extend(missed.map(|(message, reason)| Told::Missed {
                        device: name.clone(),
                        message: message.to_string(),
                        reason: reason.to_string(),
                    }));
                }
                Some(Err(problem)) => {
                    told.push(is_now(name, State::Gone(problem.to_string())));
                    open.closes(now);
                }
                None if open.link.is_none() && now >= open.again && open.plan.is_ok() => {
                    let state = open.opens(now, &mut self.nodes, self.ports);
                    told.extend(state.and_then(|state| open.tells(state)));
                }
                None => {}
            }
            incoming.extend(open.turns(&mut self.gone));
        }
        (incoming, told)
    }

    /// Sends the light that is due; says of a device that it cannot be sent to.
    pub(crate) fn shines(&mut self, lights: &[(&str, Levels)]) -> Vec<Told> {
        let now = self.begun.elapsed();
        let mut told = Vec::new();
        for open in &mut self.devices {
            let (Some(Link::Socket(socket)), Ok(Plan::Light(universe, to))) =
                (&open.link, &mut open.plan)
            else {
                continue;
            };
            let mut lights = lights.iter();
            let Some((name, levels)) = lights.find(|(name, _)| *name == open.of.name) else {
                continue;
            };
            if universe.due(levels) > now {
                continue;
            }
            let packet = universe.packet(levels, now);
            let sent = to.all().to_vec().into_iter().map(|address| {
                let result = sent(socket, address, &packet);
                to.has_sent(*address.ip(), result, now)
            });
            let sent: io::Result<Vec<bool>> = sent.collect();
            match sent {
                Ok(is_different) if is_different.contains(&true) => {
                    let says = open.plan.as_ref().map(Plan::says);
                    told.extend(says.map(|says| is_now(name, State::Open(says))));
                }
                Ok(_) => {}
                Err(problem) => {
                    told.push(is_now(name, State::Gone(problem.to_string())));
                    open.closes(now);
                }
            }
        }
        told
    }

    /// Sends the messages of OSC, each in a packet of its own (DEVICE-90), and the lines for a serial port
    /// (DEVICE-94); says of a device that it cannot be sent to, and of a message that it does not go out. What is for a
    /// device that is not there is lost (DEVICE-75).
    pub(crate) fn sends(&mut self, sent: &[Sent]) -> Vec<Told> {
        let now = self.begun.elapsed();
        let mut told = Vec::new();
        for of in sent {
            let mut devices = self.devices.iter_mut();
            let Some(open) = devices.find(|open| open.of.name == of.device) else {
                continue;
            };
            let message = message_of(&of.message);
            let result = match (&mut open.link, &open.plan, &message, &of.message) {
                (Some(Link::Port(port)), _, _, Value::String(line)) => port.sends(line),
                (Some(Link::Socket(socket)), Ok(Plan::Messages(to)), Some(message), _) => {
                    sends_a_message(socket, *to, message)
                }
                _ => continue,
            };
            let reason = match result {
                Ok(None) => continue,
                Ok(Some(reason)) => reason,
                Err(problem) => {
                    told.push(is_now(&of.device, State::Gone(problem.to_string())));
                    open.closes(now);
                    continue;
                }
            };
            // A line has no address: there it is told once for each reason.
            let (address, message) = match message {
                Some(message) => (message.address.clone(), message.to_string()),
                None => (reason.to_string(), written(&of.message)),
            };
            if self.misses(&of.device, &address) {
                told.push(Told::Missed {
                    device: of.device.clone(),
                    message: in_part(message),
                    reason: reason.to_string(),
                });
            }
        }
        told
    }

    /// Whether it is to be told that no entry of the device takes a message with this address, or that one with it
    /// does not go out: once for each.
    pub(crate) fn misses(&mut self, device: &str, address: &str) -> bool {
        let of = (device.to_string(), Some(address.to_string()));
        self.missed.len() < MISSED && self.missed.insert(of)
    }
}

/// An `OscMessage` as it goes out: its arguments are numbers, texts and truth values (DEVICE-91).
fn message_of(value: &Value) -> Option<Message> {
    let Value::OscMessage { address, arguments } = value else {
        return None;
    };
    let arguments = arguments.iter().map(|of| match of {
        Value::Int(n) => Argument::Whole((*n).into()),
        Value::Float(x) => Argument::Single(*x),
        Value::String(text) => Argument::Text(text.clone()),
        Value::Bool(is_true) => Argument::Truth(*is_true),
        _ => Argument::Other,
    });
    Some(Message {
        address: address.clone(),
        arguments: arguments.collect(),
    })
}

fn is_now(device: &str, state: State) -> Told {
    let name = device.to_string();
    Told::Device { name, state }
}

impl Open {
    /// Tries to open it, and says how it is then, unless that takes a while.
    fn opens(&mut self, now: Duration, nodes: &mut Option<Nodes>, ports: Ports) -> Option<State> {
        let plan = match &self.plan {
            Ok(plan) => plan,
            Err(reason) => return Some(State::Gone(reason.clone())),
        };
        let says = plan.says();
        match plan.link(now, nodes, ports) {
            Ok(link) => {
                self.link = Some(link);
                self.is_open().then_some(State::Open(says))
            }
            Err(problem) => {
                self.closes(now);
                Some(State::Gone(format!("{says}: {problem}")))
            }
        }
    }

    fn is_open(&self) -> bool {
        matches!(
            self.link,
            Some(Link::Socket(_) | Link::Port(_) | Link::Keys(_))
        )
    }

    /// What the program hears if it was opened or closed since it heard that last; `gone` gets its name if it was closed.
    fn turns(&mut self, gone: &mut Vec<String>) -> Option<Incoming> {
        if self.is_open() == self.is_there {
            return None;
        }
        self.is_there = !self.is_there;
        let name = self.of.name.clone();
        Some(match self.is_there {
            true => Incoming::Back(name),
            false => {
                gone.push(name.clone());
                Incoming::Gone(name)
            }
        })
    }

    /// How it is now, if it is one that takes a while to open and there is something new; waits so long for that.
    fn is_opened(&mut self, patience: Duration) -> Option<State> {
        let Some(Link::Opening(opening)) = &self.link else {
            return None;
        };
        let opened = opening.hears(patience)?;
        let says = self.plan.as_ref().map(Plan::says).unwrap_or_default();
        Some(match opened {
            Ok(port) => {
                self.link = Some(Link::Port(Box::new(port)));
                State::Open(says)
            }
            Err(problem) => State::Gone(format!("{says}: {problem}")),
        })
    }

    /// What there is to tell now that it is so: that it is open always, why it cannot be opened once.
    fn tells(&mut self, state: State) -> Option<Told> {
        let was_told = std::mem::replace(&mut self.is_told, true);
        let is_new = !was_told || matches!(state, State::Open(_));
        is_new.then(|| is_now(&self.of.name, state))
    }

    /// Whether it sends to whoever answers.
    fn asks(&self) -> bool {
        matches!(&self.plan, Ok(Plan::Light(_, To::Answering(..))))
    }

    /// Sends from now on to the devices that answer now; says so where they are others than before.
    fn goes_to_whom_answers(&mut self, nodes: &Nodes, now: Duration) -> Option<State> {
        let Ok(Plan::Light(universe, To::Answering(to, problems))) = &mut self.plan else {
            return None;
        };
        let answering = nodes.takers(universe.number(), now);
        if *to == answering {
            return None;
        }
        *to = answering;
        let to = to.as_deref().unwrap_or_default();
        problems.retain(|device, _| to.iter().any(|to| to.ip() == device));
        universe.starts_again();
        self.plan.as_ref().ok().map(|plan| State::Open(plan.says()))
    }

    fn closes(&mut self, now: Duration) {
        if let Ok(Plan::Light(_, to @ To::Answering(..))) = &mut self.plan {
            *to = To::Answering(None, BTreeMap::new());
        }
        if let Some(Link::Port(port)) = self.link.take() {
            port.closes();
        }
        self.again = now + AGAIN;
    }
}

/// Who waits for light hears that no more comes.
impl Drop for Open {
    fn drop(&mut self) {
        if let Some(Link::Port(port)) = self.link.take_if(|link| matches!(link, Link::Port(_))) {
            port.closes();
        }
        if let (Some(Link::Socket(socket)), Ok(Plan::Light(universe, to))) =
            (&self.link, &mut self.plan)
        {
            for packet in universe.ends() {
                for &address in to.all() {
                    // Nobody is left to hear that it did not get there.
                    let _ = sent(socket, address, &packet);
                }
            }
        }
    }
}

impl Plan {
    /// How the engine opens a device, or why it cannot; none where it opens no device of the kind.
    fn of(device: &Peripheral, has_keys: bool) -> Option<Result<Plan, String>> {
        let option = |word: &str| device.options.get(word).map(String::as_str);
        let number = |word: &str, from: u16, to: u16| {
            let text = option(word).unwrap_or_default();
            let number = text.parse().ok().filter(|n| (from..=to).contains(n));
            number.ok_or_else(|| format!("{word} {text} does not lie between {from} and {to}"))
        };
        match device.kind {
            "OscIn" => Some(number(":port", 1, u16::MAX).map(Plan::Osc)),
            "OscOut" => Some(number(":port", 1, u16::MAX).and_then(|port| {
                let to = address(option(":address").unwrap_or_default())?;
                Ok(Plan::Messages(SocketAddrV4::new(to, port)))
            })),
            "DmxOut" => Some(Plan::light(option, number)),
            "Serial" => Some(Plan::serial(option)),
            "Keyboard" if has_keys => Some(match option(":device") {
                None | Some(":default") => Ok(Plan::Keys),
                Some(other) => Err(format!(
                    ":device {other}: the window does not tell one keyboard from another"
                )),
            }),
            "Keyboard" => Some(Err(format!(
                "a Keyboard is there where the program performs in a window; here the line `{} :back` says that it is \
                 there, and then lines say what it delivers",
                device.name
            ))),
            kind if ONLY_LINES.contains(&kind) => Some(Err(format!(
                "the engine does not open a {kind} itself: the line `{} :back` says that it is there, and then \
                 lines say what it delivers",
                device.name
            ))),
            _ => None,
        }
    }

    fn light<'o>(
        option: impl Fn(&str) -> Option<&'o str>,
        number: impl Fn(&str, u16, u16) -> Result<u16, String>,
    ) -> Result<Plan, String> {
        let protocol = match option(":protocol") {
            None | Some(":sacn") => Protocol::Sacn,
            Some(":art-net") => Protocol::ArtNet,
            Some(written) => {
                return Err(format!(":protocol {written} is neither :sacn nor :art-net"));
            }
        };
        let universes = protocol.universes();
        let universe = number(":universe", *universes.start(), *universes.end())?;
        let to = match option(":address") {
            None => protocol.everyone(universe),
            Some(written) => Some(address(written)?),
        };
        let (id, name) = (drawn(), "fugator".to_string());
        let universe = Universe::new(protocol, universe, Sender { id, name });
        let to = match to {
            Some(to) => To::This(SocketAddrV4::new(to, protocol.port())),
            None => To::Answering(None, BTreeMap::new()),
        };
        Ok(Plan::Light(Box::new(universe), to))
    }

    fn serial<'o>(option: impl Fn(&str) -> Option<&'o str>) -> Result<Plan, String> {
        let written = option(":device").unwrap_or_default();
        if !written.starts_with('"') {
            return Err(format!(":device {written} is no name of a serial port"));
        }
        let baud = option(":baud").unwrap_or_default();
        let rate = baud.parse().ok().filter(|&baud| baud > 0);
        let rate = rate.ok_or_else(|| format!(":baud {baud} is no number of bits a second"))?;
        Ok(Plan::Serial(string_of(written), rate))
    }

    /// What it is open through. The devices that send to whoever answers share one, on which the answers come in.
    fn link(&self, now: Duration, nodes: &mut Option<Nodes>, ports: Ports) -> io::Result<Link> {
        Ok(Link::Socket(match self {
            Plan::Osc(port) => {
                let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, *port))?;
                socket.set_nonblocking(true)?;
                socket
            }
            Plan::Serial(name, baud) => return Ok(Link::Opening(Opening::begin(name, *baud))),
            Plan::Keys => return Ok(Link::Keys(Held::default())),
            Plan::Light(_, To::Answering(..)) => {
                let nodes = match nodes {
                    Some(nodes) => nodes,
                    None => nodes.insert(Nodes::begin(ports, now)?),
                };
                nodes.socket()?
            }
            Plan::Messages(to) | Plan::Light(_, To::This(to)) => {
                // Whether there is a way to it shows a socket that is bound to it. The one that sends is not, as it
                // is not to fail where nobody listens yet.
                let bound = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
                bound.set_broadcast(true)?;
                bound.connect(to)?;
                let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
                socket.set_broadcast(true)?;
                socket.set_nonblocking(true)?;
                socket
            }
        }))
    }

    fn says(&self) -> String {
        match self {
            Plan::Osc(port) => format!("OSC on port {port}"),
            Plan::Messages(to) => format!("OSC to {to}"),
            Plan::Keys => "the keyboard of the window".to_string(),
            Plan::Serial(name, baud) => format!("the serial port {name} at {baud} baud"),
            Plan::Light(universe, To::This(to)) => format!("{universe} to {}", to.ip()),
            Plan::Light(universe, To::Answering(to, problems)) => match to.as_deref() {
                None => format!("{universe} to the devices that answer"),
                Some([]) => format!("{universe}, but no device answers that it takes it"),
                Some(to) => {
                    let devices = to.iter().map(|to| match problems.get(to.ip()) {
                        None => to.ip().to_string(),
                        Some((problem, _)) => format!("{} (not now: {problem})", to.ip()),
                    });
                    format!("{universe} to {}", devices.collect::<Vec<_>>().join(", "))
                }
            },
        }
    }
}

/// The address behind `:address`: four numbers, and no name that a server would have to be asked for.
fn address(written: &str) -> Result<Ipv4Addr, String> {
    let is_a_text = written.starts_with('"');
    let address = is_a_text.then(|| string_of(written).parse().ok()).flatten();
    address.ok_or_else(|| format!(r#"{written} is no address such as "10.0.0.7""#))
}

/// The messages in the packets that are there, in their order, and how many packets are not written as the
/// protocol says.
fn packets(socket: &UdpSocket) -> io::Result<(Vec<Message>, usize)> {
    let (mut messages, mut others, mut bytes) = (Vec::new(), 0, 0);
    let mut packet = vec![0; LONGEST];
    for _ in 0..PACKETS {
        if bytes >= BYTES {
            break;
        }
        match socket.recv(&mut packet) {
            Ok(length) => {
                bytes += length;
                match osc::messages(&packet[..length]) {
                    Some(of) => messages.extend(of),
                    None => others += 1,
                }
            }
            Err(problem) if problem.kind() == ErrorKind::WouldBlock => break,
            Err(problem) if problem.kind() == ErrorKind::Interrupted => {}
            Err(problem) => return Err(problem),
        }
    }
    Ok((messages, others))
}

/// Sends a message of OSC in a packet of its own, or says why that does not go out.
fn sends_a_message(
    socket: &UdpSocket,
    to: SocketAddrV4,
    message: &Message,
) -> io::Result<Option<&'static str>> {
    let packet = match message.packet() {
        Ok(packet) => packet,
        Err(reason) => return Ok(Some(reason)),
    };
    match socket.send_to(&packet, to) {
        Ok(_) => Ok(None),
        Err(problem) if problem.kind() == ErrorKind::WouldBlock => {
            Ok(Some("the network takes no more now"))
        }
        Err(problem) if problem.raw_os_error() == Some(TOO_LONG) => Ok(Some(osc::TOO_LONG)),
        Err(problem) => Err(problem),
    }
}

/// Sends a packet. Where there is no room for it now, it is lost like one on its way; the next one comes soon.
fn sent(socket: &UdpSocket, to: SocketAddrV4, packet: &[u8]) -> io::Result<()> {
    match socket.send_to(packet, to) {
        Err(problem) if problem.kind() != ErrorKind::WouldBlock => Err(problem),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(more: &[(&str, &str)]) -> Peripheral {
        let options = [&[(":universe", "1")], more].concat();
        Peripheral {
            name: "s".to_string(),
            kind: "DmxOut",
            options: options
                .iter()
                .map(|(word, value)| (word.to_string(), value.to_string()))
                .collect(),
            is_set_up: true,
            fields: Vec::new(),
        }
    }

    #[test]
    fn a_system_says_that_a_packet_is_too_long() {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let to = socket.local_addr().unwrap();
        let problem = socket.send_to(&vec![0; LONGEST + 1], to).unwrap_err();
        assert_eq!(problem.raw_os_error(), Some(TOO_LONG), "{problem}");
    }

    /// DEVICE-52, DEVICE-54: the program hears of a device that goes in the tick in which a swap changes it, and
    /// that the new one comes back.
    #[test]
    fn a_device_that_goes_with_a_swap_comes_back() {
        let taken = UdpSocket::bind("0.0.0.0:0").unwrap();
        let port = taken.local_addr().unwrap().port();
        let device = |device: &str| Peripheral {
            name: "s".to_string(),
            kind: "OscIn",
            options: [(":port", port.to_string()), (":device", device.to_string())]
                .map(|(word, value)| (word.to_string(), value))
                .into(),
            is_set_up: true,
            fields: Vec::new(),
        };
        let mut network = Network::default();
        network.opens(&[device("a")], Duration::ZERO);
        assert!(matches!(network.comes_in().0[..], [Incoming::Gone(_)]));
        drop(taken);
        network.opens(&[device("b")], Duration::ZERO);
        assert!(matches!(network.comes_in().0[..], [Incoming::Back(_)]));
        assert!(network.comes_in().0.is_empty());
    }

    /// LIGHT-01 to LIGHT-04, LIGHT-06: `:protocol` says how light goes out, and without an address it goes to more
    /// than one.
    #[test]
    fn light_says_how_it_goes_out_and_to_whom() {
        let plan = |more: &[(&str, &str)]| match Plan::of(&light(more), false).unwrap() {
            Ok(Plan::Light(universe, to)) => Ok((universe.to_string(), to)),
            Ok(_) => panic!("light goes out as light"),
            Err(why) => Err(why),
        };
        let art_net = (":protocol", ":art-net");
        assert_eq!(plan(&[]), plan(&[(":protocol", ":sacn")]));
        let (name, to) = plan(&[]).unwrap();
        assert!(matches!(to, To::This(to) if to.ip().is_multicast()));
        let (other, to) = plan(&[art_net]).unwrap();
        assert!(name != other && matches!(to, To::Answering(None, _)));
        let address = (":address", "\"10.0.0.7\"");
        for protocol in [(":protocol", ":sacn"), art_net] {
            let (_, to) = plan(&[protocol, address]).unwrap();
            assert!(matches!(to, To::This(to) if to.ip().to_string() == "10.0.0.7"));
        }
        let open = plan(&[(":protocol", ":dali"), address]);
        assert!(open.is_err(), "NR-220 asks what this is");
    }

    /// LIGHT-06: Art-Net without an address goes to a device once it has answered that it takes the universe.
    #[test]
    fn light_goes_to_the_devices_that_answer() {
        let device = UdpSocket::bind("127.0.0.1:0").unwrap();
        device
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut network = Network {
            ports: Ports {
                here: "127.0.0.1:0".parse().unwrap(),
                there: device.local_addr().unwrap().port(),
                only: Some([127, 0, 0, 1].into()),
            },
            ..Network::default()
        };
        let art_net = light(&[(":protocol", ":art-net")]);
        let told = network.opens(std::slice::from_ref(&art_net), Duration::ZERO);
        assert!(matches!(
            &told[..],
            [Told::Device {
                state: State::Open(_),
                ..
            }]
        ));
        let mut packet = [0; 600];
        let (length, asker) = device.recv_from(&mut packet).unwrap();
        assert_eq!(length, 14);
        // Nobody has answered, so nothing goes out, however often the light stays as it is.
        for _ in 0..5 {
            assert!(network.shines(&[("s", [2; 512])]).is_empty());
            std::thread::sleep(Duration::from_millis(30));
        }

        let mut answer = [0; 239];
        answer[..10].copy_from_slice(b"Art-Net\0\x00\x21");
        (answer[174], answer[190]) = (0x80, 1);
        device.send_to(&answer, asker).unwrap();
        let begun = Instant::now();
        let told = loop {
            let (incoming, told) = network.comes_in();
            assert!(incoming.is_empty() && begun.elapsed() < Duration::from_secs(5));
            if !told.is_empty() {
                break told;
            }
        };
        let [
            Told::Device {
                state: State::Open(how),
                ..
            },
        ] = &told[..]
        else {
            panic!("{told:?}")
        };
        assert!(how.ends_with(" to 127.0.0.1"), "{how}");
        // It has the light at once, though that does not change.
        assert!(network.shines(&[("s", [2; 512])]).is_empty());
        device
            .set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        let (length, from) = device.recv_from(&mut packet).unwrap();
        assert_eq!((length, from), (530, asker));
        assert_eq!(packet[18..530], [2; 512]);

        // Without the device nobody asks any more, and the port is free.
        network.opens(&[], Duration::ZERO);
        assert!(network.nodes.is_none());
        UdpSocket::bind(asker).unwrap();
    }
    /// A device that cannot be sent to is told once, does not keep the others from their light, and is told again
    /// when it gets some.
    #[test]
    fn a_device_that_cannot_be_reached_is_told_once() {
        let at = Duration::from_millis;
        let device = Ipv4Addr::LOCALHOST;
        let fails = || Err(ErrorKind::HostUnreachable.into());
        let mut to = To::Answering(None, BTreeMap::new());
        let mut told = Vec::new();
        for (is_sent, now) in [
            (true, 0),
            (false, 1),
            (false, 2),
            (true, 3),
            (true, 2502),
            (true, 2503),
        ] {
            let result = if is_sent { Ok(()) } else { fails() };
            if to.has_sent(device, result, at(now)).unwrap() {
                told.push(now);
            }
        }
        assert_eq!(told, [1, 2502]);
        let mut to = To::This(SocketAddrV4::new(device, 1));
        assert!(to.has_sent(device, fails(), at(0)).is_err());
    }
}
