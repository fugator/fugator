//! The devices of a program that plays which the engine opens itself: messages of OSC that come in, and light
//! that goes out as sACN or Art-Net, both over UDP and IPv4. What the others deliver only lines say.
//!
//! A device that cannot be opened is gone for the program (DEVICE-52) until a later attempt succeeds, and the
//! program goes on without it (DEVICE-60). Over a swap one stays open whose declaration opens the same
//! (DEVICE-54).

use std::collections::HashSet;
use std::hash::{BuildHasher, RandomState};
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

use crate::command::State;
use crate::compute::string_of;
use crate::dmx::{Levels, Protocol, Sender, Universe};
use crate::osc::{self, Message};
use crate::play::{Incoming, Peripheral};

/// How long the engine waits before it tries again to open a device.
const AGAIN: Duration = Duration::from_secs(1);
/// The most packets that a device takes in within one tick of `show`; those behind them wait for the next.
const PACKETS: usize = 1000;
/// The longest packet that UDP carries.
const LONGEST: usize = 65_535;
/// Of how many addresses that no entry takes the engine says so.
const MISSED: usize = 100;

/// The devices of a program that plays.
pub(crate) struct Network {
    begun: Instant,
    /// The number of this sender of light, which no other one has.
    id: [u8; 16],
    devices: Vec<Open>,
    /// The device and the address of the messages that no entry took.
    missed: HashSet<(String, String)>,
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
}

/// How a device is opened.
#[derive(Clone, Debug)]
enum Plan {
    /// Messages of OSC come in on this port.
    Osc(u16),
    /// Light goes out to there.
    Light(Protocol, u16, Ipv4Addr),
}

/// A device that is open.
enum Link {
    Osc(UdpSocket),
    Light(UdpSocket, SocketAddrV4, Box<Universe>),
}

impl Default for Network {
    fn default() -> Network {
        // The two halves are as good as drawn by lot, and the bits that say so stand where a UUID has them.
        let [a, b] = [0, 1].map(|half| RandomState::new().hash_one(half).to_be_bytes());
        let mut id: [u8; 16] = std::array::from_fn(|k| if k < 8 { a[k] } else { b[k - 8] });
        id[6] = id[6] & 0x0F | 0x40;
        id[8] = id[8] & 0x3F | 0x80;
        Network {
            begun: Instant::now(),
            id,
            devices: Vec::new(),
            missed: HashSet::new(),
        }
    }
}

impl Network {
    /// Opens the devices of a program, and closes those that it no longer has. Says of each that has changed how it
    /// is.
    pub(crate) fn opens(&mut self, devices: &[Peripheral]) -> Vec<(String, State)> {
        let mut before = std::mem::take(&mut self.devices);
        let names = before.iter().map(|open| &open.of.name);
        let closed = names.filter(|&name| devices.iter().all(|of| of.name != *name));
        let mut states: Vec<_> = closed.map(|name| (name.clone(), State::Closed)).collect();
        before.retain(|open| devices.contains(&open.of));
        self.missed.clear();
        for of in devices {
            if let Some(stays) = before.iter().position(|open| open.of == *of) {
                self.devices.push(before.swap_remove(stays));
                continue;
            }
            // What a program opens it does not have to read as one that is missing (W-HINWEIS-23).
            let Some(plan) = Plan::of(of).filter(|_| of.is_set_up) else {
                continue;
            };
            let mut open = Open {
                of: of.clone(),
                plan,
                link: None,
                again: Duration::ZERO,
                is_there: true,
            };
            let state = open.opens(self.id, self.begun.elapsed());
            states.push((of.name.clone(), state));
            self.devices.push(open);
        }
        states
    }

    /// What has come in since the last tick, and what there is to tell of the devices.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<(String, State)>) {
        let now = self.begun.elapsed();
        let (mut incoming, mut states) = (Vec::new(), Vec::new());
        for open in &mut self.devices {
            let name = &open.of.name;
            if let Some(Link::Osc(socket)) = &open.link {
                match packets(socket) {
                    Ok(messages) if !open.is_there => drop(messages),
                    Ok(messages) => incoming.extend(
                        messages
                            .into_iter()
                            .map(|message| Incoming::Message(name.clone(), message)),
                    ),
                    Err(problem) => {
                        states.push((name.clone(), State::Gone(problem.to_string())));
                        open.closes(now);
                    }
                }
            } else if open.link.is_none() && now >= open.again && open.plan.is_ok() {
                // Why it cannot be opened was told when it was tried first.
                let state = open.opens(self.id, now);
                if matches!(state, State::Open(_)) {
                    states.push((open.of.name.clone(), state));
                }
            }
            if open.link.is_some() != open.is_there {
                open.is_there = !open.is_there;
                let name = open.of.name.clone();
                incoming.push(match open.is_there {
                    true => Incoming::Back(name),
                    false => Incoming::Gone(name),
                });
            }
        }
        (incoming, states)
    }

    /// Sends the light that is due; says of a device that it cannot be sent to.
    pub(crate) fn shines(&mut self, lights: &[(&str, Levels)]) -> Vec<(String, State)> {
        let now = self.begun.elapsed();
        let mut states = Vec::new();
        for open in &mut self.devices {
            let Some(Link::Light(socket, to, universe)) = &mut open.link else {
                continue;
            };
            let mut lights = lights.iter();
            let Some((name, levels)) = lights.find(|(name, _)| *name == open.of.name) else {
                continue;
            };
            if universe.due(levels) > now {
                continue;
            }
            if let Err(problem) = sent(socket, *to, &universe.packet(levels, now)) {
                states.push((name.to_string(), State::Gone(problem.to_string())));
                open.closes(now);
            }
        }
        states
    }

    /// Whether it is to be told that no entry of the device takes a message with this address: once for each.
    pub(crate) fn misses(&mut self, device: &str, address: &str) -> bool {
        let of = (device.to_string(), address.to_string());
        self.missed.len() < MISSED && self.missed.insert(of)
    }
}

impl Open {
    /// Tries to open it, and says how it is then.
    fn opens(&mut self, id: [u8; 16], now: Duration) -> State {
        let plan = match &self.plan {
            Ok(plan) => plan,
            Err(reason) => return State::Gone(reason.clone()),
        };
        let says = plan.says();
        match plan.link(id) {
            Ok(link) => {
                self.link = Some(link);
                State::Open(says)
            }
            Err(problem) => {
                self.closes(now);
                State::Gone(format!("{says}: {problem}"))
            }
        }
    }

    fn closes(&mut self, now: Duration) {
        self.link = None;
        self.again = now + AGAIN;
    }
}

/// Who waits for light hears that no more comes.
impl Drop for Open {
    fn drop(&mut self) {
        if let Some(Link::Light(socket, to, universe)) = &mut self.link {
            for packet in universe.ends() {
                // Nobody is left to hear that it did not get there.
                let _ = sent(socket, *to, &packet);
            }
        }
    }
}

impl Plan {
    /// How the engine opens a device, or why it cannot; none where it opens no device of the kind.
    fn of(device: &Peripheral) -> Option<Result<Plan, String>> {
        let option = |word: &str| device.options.get(word).map(String::as_str);
        let number = |word: &str, from: u16, to: u16| {
            let text = option(word).unwrap_or_default();
            let number = text.parse().ok().filter(|n| (from..=to).contains(n));
            number.ok_or_else(|| format!("{word} {text} does not lie between {from} and {to}"))
        };
        match device.kind {
            "OscIn" => Some(number(":port", 1, u16::MAX).map(Plan::Osc)),
            "DmxOut" => Some(Plan::light(option, number)),
            _ => None,
        }
    }

    fn light<'o>(
        option: impl Fn(&str) -> Option<&'o str>,
        number: impl Fn(&str, u16, u16) -> Result<u16, String>,
    ) -> Result<Plan, String> {
        let protocol = match option(":protocol") {
            None => Protocol::Sacn,
            Some(written) => return Err(format!("no rule says what {written} is as a protocol")),
        };
        let universes = protocol.universes();
        let universe = number(":universe", *universes.start(), *universes.end())?;
        let to = match option(":address") {
            None => protocol.everyone(universe),
            Some(written) => {
                let is_a_text = written.starts_with('"');
                let address = is_a_text.then(|| string_of(written).parse().ok()).flatten();
                address.ok_or_else(|| format!(r#"{written} is no address such as "10.0.0.7""#))?
            }
        };
        Ok(Plan::Light(protocol, universe, to))
    }

    fn link(&self, id: [u8; 16]) -> io::Result<Link> {
        match *self {
            Plan::Osc(port) => {
                let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port))?;
                socket.set_nonblocking(true)?;
                Ok(Link::Osc(socket))
            }
            Plan::Light(protocol, universe, to) => {
                let to = SocketAddrV4::new(to, protocol.port());
                // Whether there is a way to it shows a socket that is bound to it. The one that sends is not, as it
                // is not to fail where nobody listens yet.
                let bound = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
                bound.set_broadcast(true)?;
                bound.connect(to)?;
                let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
                socket.set_broadcast(true)?;
                socket.set_nonblocking(true)?;
                let name = "fugator".to_string();
                let universe = Universe::new(protocol, universe, Sender { id, name });
                Ok(Link::Light(socket, to, Box::new(universe)))
            }
        }
    }

    fn says(&self) -> String {
        match self {
            Plan::Osc(port) => format!("OSC on port {port}"),
            Plan::Light(protocol, universe, to) => {
                let protocol = match protocol {
                    Protocol::Sacn => "sACN",
                    Protocol::ArtNet => "Art-Net",
                };
                format!("universe {universe} as {protocol} to {to}")
            }
        }
    }
}

/// The messages in the packets that are there, in their order. A packet that is not written as the protocol says
/// is none.
fn packets(socket: &UdpSocket) -> io::Result<Vec<Message>> {
    let mut messages = Vec::new();
    let mut packet = vec![0; LONGEST];
    for _ in 0..PACKETS {
        match socket.recv(&mut packet) {
            Ok(length) => messages.extend(osc::messages(&packet[..length]).unwrap_or_default()),
            Err(problem) if problem.kind() == ErrorKind::WouldBlock => break,
            Err(problem) if problem.kind() == ErrorKind::Interrupted => {}
            Err(problem) => return Err(problem),
        }
    }
    Ok(messages)
}

/// Sends a packet. Where there is no room for it now, it is lost like one on its way; the next one comes soon.
fn sent(socket: &UdpSocket, to: SocketAddrV4, packet: &[u8]) -> io::Result<()> {
    match socket.send_to(packet, to) {
        Err(problem) if problem.kind() != ErrorKind::WouldBlock => Err(problem),
        _ => Ok(()),
    }
}
