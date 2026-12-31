//! The 512 channels of a universe of light on the network, as packets of sACN (ANSI E1.31) and of Art-Net, and
//! when one is to be sent.
//!
//! A light holds what was given to it last (DEVICE-63), so a sender goes on with it: at once where a channel
//! changes, but not more often than a cable of DMX carries it, a few times more, as a packet may get lost,
//! and then again and again before a receiver takes the sender for lost.

use std::fmt;
use std::net::Ipv4Addr;
use std::time::Duration;

/// Where the channels of a universe stand, from the first to the last.
pub type Levels = [u8; 512];

/// How the channels are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    Sacn,
    ArtNet,
}

impl Protocol {
    /// The port that receivers listen to.
    pub fn port(self) -> u16 {
        match self {
            Protocol::Sacn => 5568,
            Protocol::ArtNet => 6454,
        }
    }

    /// The numbers that a universe can have.
    pub fn universes(self) -> std::ops::RangeInclusive<u16> {
        match self {
            Protocol::Sacn => 1..=63999,
            Protocol::ArtNet => 0..=32767,
        }
    }

    /// The number of the first packet, and of the one after 255.
    fn first(self) -> u8 {
        match self {
            Protocol::Sacn => 0,
            // With 0 a sender says that it does not count its packets.
            Protocol::ArtNet => 1,
        }
    }

    /// The address at which whoever wants a universe listens to it (LIGHT-02); Art-Net has none (LIGHT-06).
    pub fn everyone(self, universe: u16) -> Option<Ipv4Addr> {
        match self {
            Protocol::Sacn => {
                let [high, low] = universe.to_be_bytes();
                Some(Ipv4Addr::new(239, 255, high, low))
            }
            Protocol::ArtNet => None,
        }
    }
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Protocol::Sacn => "sACN",
            Protocol::ArtNet => "Art-Net",
        })
    }
}

/// Who sends: a number that no other sender has, and a name for people.
#[derive(Clone, Debug)]
pub struct Sender {
    pub id: [u8; 16],
    pub name: String,
}

/// A universe on its way.
#[derive(Clone, Debug)]
pub struct Universe {
    protocol: Protocol,
    number: u16,
    sender: Sender,
    /// The number of the next packet.
    sequence: u8,
    /// What was sent last, when, and how often in a row.
    last: Option<(Levels, Duration, u32)>,
}

/// The shortest time between two packets: a cable of DMX carries all channels 44 times in a second.
const SHORTEST: Duration = Duration::from_nanos(1_000_000_000 / 44);
/// The longest time between two packets.
const LONGEST: Duration = Duration::from_millis(800);
/// How often the same channels are sent before the sender waits longer.
const REPEATED: u32 = 3;

impl fmt::Display for Universe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "universe {} as {}", self.number, self.protocol)
    }
}

impl Universe {
    pub fn new(protocol: Protocol, number: u16, sender: Sender) -> Universe {
        Universe {
            protocol,
            number,
            sender,
            sequence: protocol.first(),
            last: None,
        }
    }

    pub fn number(&self) -> u16 {
        self.number
    }

    /// Whether the lamps are the same, whoever sends.
    pub(crate) fn is_the_same(&self, other: &Universe) -> bool {
        (self.protocol, self.number) == (other.protocol, other.number)
    }

    /// Someone new listens, and is not to wait for the next change.
    pub fn starts_again(&mut self) {
        if let Some((_, _, times)) = &mut self.last {
            *times = 0;
        }
    }

    /// When the next packet is to be sent if the channels stand so; times count from any one moment.
    pub fn due(&self, levels: &Levels) -> Duration {
        match &self.last {
            None => Duration::ZERO,
            Some((sent, at, times)) if sent == levels && *times >= REPEATED => *at + LONGEST,
            Some((_, at, _)) => *at + SHORTEST,
        }
    }

    /// The packet to send now.
    pub fn packet(&mut self, levels: &Levels, now: Duration) -> Vec<u8> {
        let times = match &self.last {
            Some((sent, _, times)) if sent == levels => times.saturating_add(1),
            _ => 1,
        };
        self.last = Some((*levels, now, times));
        self.written(levels, false)
    }

    /// The last packets: with sACN they say that no more come, so that nobody waits for this sender.
    pub fn ends(&mut self) -> Vec<Vec<u8>> {
        match (&self.last, self.protocol) {
            (Some((levels, ..)), Protocol::Sacn) => {
                let levels = *levels;
                (0..REPEATED).map(|_| self.written(&levels, true)).collect()
            }
            _ => Vec::new(),
        }
    }

    fn written(&mut self, levels: &Levels, ends: bool) -> Vec<u8> {
        let sequence = self.sequence;
        self.sequence = sequence.checked_add(1).unwrap_or(self.protocol.first());
        match self.protocol {
            Protocol::Sacn => self.sacn(sequence, levels, ends),
            Protocol::ArtNet => art_net(self.number, sequence, levels),
        }
    }

    fn sacn(&self, sequence: u8, levels: &Levels, ends: bool) -> Vec<u8> {
        let mut packet = Vec::with_capacity(638);
        // How long the packet is from here on, with the sign of a length.
        let rest = |packet: &Vec<u8>| (0x7000 | (638 - packet.len()) as u16).to_be_bytes();
        // The layer around everything: the protocol, that light comes, and the sender.
        packet.extend([0x00, 0x10, 0x00, 0x00]);
        packet.extend(b"ASC-E1.17\0\0\0");
        packet.extend(rest(&packet));
        packet.extend([0, 0, 0, 4]);
        packet.extend(self.sender.id);
        // The universe: the name of the sender, how much it counts beside others, no universe to wait for.
        packet.extend(rest(&packet));
        packet.extend([0, 0, 0, 2]);
        packet.extend(named(&self.sender.name));
        packet.push(100);
        packet.extend([0, 0]);
        packet.push(sequence);
        packet.push(if ends { 0x40 } else { 0 });
        packet.extend(self.number.to_be_bytes());
        // The channels: one after the other, behind a zero that says that these are levels.
        packet.extend(rest(&packet));
        packet.extend([0x02, 0xA1, 0, 0, 0, 1]);
        packet.extend(513_u16.to_be_bytes());
        packet.push(0);
        packet.extend(levels);
        packet
    }
}

/// A name in 64 bytes, of which the last is a zero.
fn named(name: &str) -> [u8; 64] {
    let mut bytes = [0; 64];
    let name = &name[..name.floor_char_boundary(63)];
    bytes[..name.len()].copy_from_slice(name.as_bytes());
    bytes
}

fn art_net(universe: u16, sequence: u8, levels: &Levels) -> Vec<u8> {
    let mut packet = Vec::with_capacity(530);
    packet.extend(b"Art-Net\0");
    packet.extend(0x5000_u16.to_le_bytes());
    packet.extend(14_u16.to_be_bytes());
    packet.push(sequence);
    packet.push(0); // The input of the sender that the channels come from: there is none.
    packet.extend(universe.to_le_bytes());
    packet.extend(512_u16.to_be_bytes());
    packet.extend(levels);
    packet
}
