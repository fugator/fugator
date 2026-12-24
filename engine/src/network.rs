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

use crate::command::{State, Told};
use crate::compute::string_of;
use crate::dmx::{Levels, Protocol, Sender, Universe};
use crate::osc::{self, Message};
use crate::play::{Incoming, Peripheral};

/// How long the engine waits before it tries again to open a device.
const AGAIN: Duration = Duration::from_secs(1);
/// How many packets and how many bytes a device takes in within one tick of `show`; what is behind them waits
/// for the next, and a sender of more loses some, but does not hold up the program.
const PACKETS: usize = 1000;
const BYTES: usize = 1 << 17;
/// The longest packet that UDP carries.
const LONGEST: usize = 65_535;
/// Of how many addresses that no entry takes the engine says so.
const MISSED: usize = 100;

/// The devices of a program that plays.
pub(crate) struct Network {
    begun: Instant,
    devices: Vec<Open>,
    /// The device and the address of the messages that no entry took; without one, a packet that was no message.
    missed: HashSet<(String, Option<String>)>,
    /// The devices that went away with the tick of `show` that begins.
    gone: Vec<String>,
}

/// A device, open or not.
struct Open {
    of: Peripheral,
    /// What opens it, or why nothing does.
    plan: Result<Plan, String>,
    link: Option<UdpSocket>,
    /// When the next attempt is due.
    again: Duration,
    /// Whether the program takes it for open.
    is_there: bool,
}

/// How a device is opened.
enum Plan {
    /// Messages of OSC come in on this port.
    Osc(u16),
    /// Light goes out to there. The packets are counted on when the device is opened again.
    Light(Box<Universe>, SocketAddrV4),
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
            missed: HashSet::new(),
            gone: Vec::new(),
        }
    }
}

impl Network {
    /// Opens the devices of a program, and closes those that it no longer has. Says of each that has changed how it
    /// is.
    pub(crate) fn opens(&mut self, devices: &[Peripheral]) -> Vec<Told> {
        // What a program does not say enough of it does not have to read as one that is missing (W-HINWEIS-23).
        let planned = |of: &Peripheral| Plan::of(of).filter(|_| of.is_set_up);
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
            };
            let state = open.opens(self.begun.elapsed());
            told.push(is_now(&of.name, state));
            self.devices.push(open);
        }
        told
    }

    /// What has come in since the last tick, and what there is to tell of the devices.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let now = self.begun.elapsed();
        let (mut incoming, mut told) = (Vec::new(), Vec::new());
        self.gone.clear();
        for open in &mut self.devices {
            let name = &open.of.name;
            if let (Some(socket), Ok(Plan::Osc(_))) = (&open.link, &open.plan) {
                match packets(socket) {
                    Ok(_) if !open.is_there => {}
                    Ok((messages, others)) => {
                        let messages = messages.into_iter();
                        incoming.extend(messages.map(|of| Incoming::Message(name.clone(), of)));
                        if others > 0 && self.missed.insert((name.clone(), None)) {
                            told.push(Told::Missed {
                                device: name.clone(),
                                message: "a packet".to_string(),
                                reason: "it is no message of OSC".to_string(),
                            });
                        }
                    }
                    Err(problem) => {
                        told.push(is_now(name, State::Gone(problem.to_string())));
                        open.closes(now);
                    }
                }
            } else if open.link.is_none() && now >= open.again && open.plan.is_ok() {
                // Why it cannot be opened was told when it was tried first.
                let state = open.opens(now);
                if matches!(state, State::Open(_)) {
                    told.push(is_now(&open.of.name, state));
                }
            }
            if open.link.is_some() != open.is_there {
                open.is_there = !open.is_there;
                let name = open.of.name.clone();
                incoming.push(match open.is_there {
                    true => Incoming::Back(name),
                    false => {
                        self.gone.push(name.clone());
                        Incoming::Gone(name)
                    }
                });
            }
        }
        (incoming, told)
    }

    /// Sends the light that is due; says of a device that it cannot be sent to.
    pub(crate) fn shines(&mut self, lights: &[(&str, Levels)]) -> Vec<Told> {
        let now = self.begun.elapsed();
        let mut told = Vec::new();
        for open in &mut self.devices {
            let (Some(socket), Ok(Plan::Light(universe, to))) = (&open.link, &mut open.plan) else {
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
                told.push(is_now(name, State::Gone(problem.to_string())));
                open.closes(now);
            }
        }
        told
    }

    /// Whether it is to be told that no entry of the device takes a message with this address: once for each.
    pub(crate) fn misses(&mut self, device: &str, address: &str) -> bool {
        let of = (device.to_string(), Some(address.to_string()));
        self.missed.len() < MISSED && self.missed.insert(of)
    }
}

fn is_now(device: &str, state: State) -> Told {
    let name = device.to_string();
    Told::Device { name, state }
}

impl Open {
    /// Tries to open it, and says how it is then.
    fn opens(&mut self, now: Duration) -> State {
        let plan = match &self.plan {
            Ok(plan) => plan,
            Err(reason) => return State::Gone(reason.clone()),
        };
        let says = plan.says();
        match plan.link() {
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
        if let (Some(socket), Ok(Plan::Light(universe, to))) = (&self.link, &mut self.plan) {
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
        let (id, name) = (drawn(), "fugator".to_string());
        let universe = Universe::new(protocol, universe, Sender { id, name });
        let to = SocketAddrV4::new(to, protocol.port());
        Ok(Plan::Light(Box::new(universe), to))
    }

    fn link(&self) -> io::Result<UdpSocket> {
        match self {
            Plan::Osc(port) => {
                let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, *port))?;
                socket.set_nonblocking(true)?;
                Ok(socket)
            }
            Plan::Light(_, to) => {
                // Whether there is a way to it shows a socket that is bound to it. The one that sends is not, as it
                // is not to fail where nobody listens yet.
                let bound = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
                bound.set_broadcast(true)?;
                bound.connect(to)?;
                let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
                socket.set_broadcast(true)?;
                socket.set_nonblocking(true)?;
                Ok(socket)
            }
        }
    }

    fn says(&self) -> String {
        match self {
            Plan::Osc(port) => format!("OSC on port {port}"),
            Plan::Light(universe, to) => format!("{universe} to {}", to.ip()),
        }
    }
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

/// Sends a packet. Where there is no room for it now, it is lost like one on its way; the next one comes soon.
fn sent(socket: &UdpSocket, to: SocketAddrV4, packet: &[u8]) -> io::Result<()> {
    match socket.send_to(packet, to) {
        Err(problem) if problem.kind() != ErrorKind::WouldBlock => Err(problem),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::{Incoming, Network, Peripheral, UdpSocket};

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
        };
        let mut network = Network::default();
        network.opens(&[device("a")]);
        assert!(matches!(network.comes_in().0[..], [Incoming::Gone(_)]));
        drop(taken);
        network.opens(&[device("b")]);
        assert!(matches!(network.comes_in().0[..], [Incoming::Back(_)]));
        assert!(network.comes_in().0.is_empty());
    }
}
