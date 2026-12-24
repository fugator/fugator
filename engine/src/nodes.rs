//! Who in the network takes a universe of light as Art-Net: every device there is asked again and again, and
//! answers with the universes that it takes (LIGHT-06).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::time::Duration;

/// How often the devices are asked.
const ASKS: Duration = Duration::from_millis(2500);
/// How long a device has to answer.
const ANSWERS: Duration = Duration::from_secs(3);
/// How long an answer counts: a few of the next ones may get lost.
const COUNTS: Duration = Duration::from_secs(10);
/// How many packets are taken in at once, and how many answers are kept.
const MANY: usize = 1000;
/// More than any packet of Art-Net has.
const LONGEST: usize = 2048;

/// The question: fourth version of Art-Net, and answer again when something changes, too.
const QUESTION: &[u8; 14] = b"Art-Net\0\x00\x20\x00\x0E\x02\x00";

/// Where the questions go and the answers come in.
#[derive(Clone, Copy)]
pub(crate) struct Ports {
    /// Where the answers come in.
    pub here: SocketAddrV4,
    /// Where the devices listen, for questions and for light.
    pub there: u16,
    /// The one who is asked in place of everyone.
    pub only: Option<Ipv4Addr>,
}

/// The devices that have answered.
pub(crate) struct Nodes {
    socket: UdpSocket,
    ports: Ports,
    begun: Duration,
    asked: Duration,
    /// The universes that a part of a device takes, and when it said so.
    answers: BTreeMap<(Ipv4Addr, u8), (Vec<u16>, Duration)>,
}

impl Nodes {
    /// Asks for the first time.
    pub(crate) fn begin(ports: Ports, now: Duration) -> io::Result<Nodes> {
        let port = ports.here.port();
        let socket = UdpSocket::bind(ports.here).map_err(|problem| {
            let of = format!("port {port}, on which the devices answer: {problem}");
            io::Error::new(problem.kind(), of)
        })?;
        socket.set_broadcast(true)?;
        socket.set_nonblocking(true)?;
        let mut nodes = Nodes {
            socket,
            ports,
            begun: now,
            asked: now,
            answers: BTreeMap::new(),
        };
        nodes.asks(now)?;
        Ok(nodes)
    }

    /// A socket to send light from.
    pub(crate) fn socket(&self) -> io::Result<UdpSocket> {
        self.socket.try_clone()
    }

    /// Takes in the answers, and asks again when it is time to; fails where nobody can be asked any more.
    pub(crate) fn goes_on(&mut self, now: Duration) -> io::Result<()> {
        let mut packet = [0; LONGEST];
        for _ in 0..MANY {
            match self.socket.recv_from(&mut packet) {
                Ok((length, SocketAddr::V4(from))) => {
                    let Some((part, universes)) = answer(&packet[..length]) else {
                        continue;
                    };
                    let of = (*from.ip(), part);
                    if self.answers.len() < MANY || self.answers.contains_key(&of) {
                        self.answers.insert(of, (universes, now));
                    }
                }
                Err(problem) if problem.kind() == ErrorKind::WouldBlock => break,
                // Windows says here that a packet sent before has reached nobody.
                Err(problem) if problem.kind() == ErrorKind::ConnectionReset => {}
                Err(problem) if problem.kind() == ErrorKind::Interrupted => {}
                Err(problem) => return Err(problem),
                Ok(_) => {}
            }
        }
        self.answers.retain(|_, (_, at)| now < *at + COUNTS);
        match now < self.asked + ASKS {
            true => Ok(()),
            false => self.asks(now),
        }
    }

    /// The devices that take a universe; none as long as the first may still answer.
    pub(crate) fn takers(&self, universe: u16, now: Duration) -> Option<Vec<SocketAddrV4>> {
        let answers = self.answers.iter();
        let takers = answers.filter(|(_, (universes, _))| universes.contains(&universe));
        let takers: BTreeSet<_> = takers.map(|((device, _), _)| *device).collect();
        let is_known = !takers.is_empty() || now >= self.begun + ANSWERS;
        let port = self.ports.there;
        is_known.then(|| {
            takers
                .into_iter()
                .map(|of| SocketAddrV4::new(of, port))
                .collect()
        })
    }

    /// A device cannot be sent to; it takes light again when it answers again.
    pub(crate) fn forgets(&mut self, device: Ipv4Addr) {
        self.answers.retain(|(of, _), _| *of != device);
    }

    fn asks(&mut self, now: Duration) -> io::Result<()> {
        self.asked = now;
        let devices = match self.ports.only {
            Some(device) => vec![device],
            None => everyone(),
        };
        let mut result = Ok(());
        let mut is_asked = false;
        for device in devices {
            match self.socket.send_to(QUESTION, (device, self.ports.there)) {
                Err(problem) if problem.kind() != ErrorKind::WouldBlock => result = Err(problem),
                _ => is_asked = true,
            }
        }
        if is_asked { Ok(()) } else { result }
    }
}

/// Which part of a device a packet is the answer of, and the universes that the part takes; none for any other
/// packet.
fn answer(packet: &[u8]) -> Option<(u8, Vec<u16>)> {
    if !packet.starts_with(b"Art-Net\0\x00\x21") || packet.len() < 194 {
        return None;
    }
    // Four ports, each of which sends the light on or gives some to the network; the universe of one that gives
    // counts too, as Art-Net says.
    let above = u16::from(packet[18] & 0x7F) << 8 | u16::from(packet[19] & 0x0F) << 4;
    let ports = [(0x80, 190), (0x40, 186)]
        .into_iter()
        .flat_map(|(bit, first)| {
            let ports = (0..4).filter(move |port| packet[174 + port] & bit != 0);
            ports.map(move |port| above | u16::from(packet[first + port] & 0x0F))
        });
    // A device that has only one part says 0 or 1.
    let part = packet.get(211).copied().unwrap_or(0).max(1);
    Some((part, ports.collect()))
}

/// The addresses at which everyone listens, in each network that this computer is in. Only Linux says in a file
/// which these are; elsewhere it is one address, for the network that the system takes for that.
fn everyone() -> Vec<Ipv4Addr> {
    let networks = std::fs::read_to_string("/proc/net/route").unwrap_or_default();
    let everyone = in_networks(&networks);
    match everyone.is_empty() {
        true => vec![Ipv4Addr::BROADCAST],
        false => everyone,
    }
}

/// The address at which everyone listens, of each network in the table of Linux that needs no way through another
/// computer.
fn in_networks(table: &str) -> Vec<Ipv4Addr> {
    let everyone = table.lines().filter_map(|line| {
        let columns: Vec<&str> = line.split_whitespace().collect();
        let address = |column: usize| {
            let written = columns.get(column)?;
            let bytes = u32::from_str_radix(written, 16).ok()?.to_ne_bytes();
            Some(u32::from_be_bytes(bytes))
        };
        let (network, through, mask) = (address(1)?, address(2)?, address(7)?);
        let has_more_than_two = mask != 0 && mask < u32::MAX - 1;
        (through == 0 && has_more_than_two).then(|| Ipv4Addr::from(network | !mask))
    });
    everyone.collect::<BTreeSet<_>>().into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The answer of a part of a device, of which two ports send light on and one gives some.
    fn answered(part: u8) -> Vec<u8> {
        let mut packet = vec![0; 239];
        packet[..10].copy_from_slice(b"Art-Net\0\x00\x21");
        (packet[18], packet[19], packet[211]) = (0x01, 0x02, part);
        packet[174..178].copy_from_slice(&[0x80, 0x00, 0x80, 0x40]);
        packet[186..190].copy_from_slice(&[1, 2, 3, 4]);
        packet[190..194].copy_from_slice(&[5, 6, 7, 8]);
        packet
    }

    #[test]
    fn an_answer_names_universes() {
        let packet = answered(2);
        assert_eq!(answer(&packet), Some((2, vec![0x125, 0x127, 0x124])));
        assert_eq!(
            answer(&packet[..200]).unwrap().0,
            answer(&answered(0)).unwrap().0
        );
        for length in 0..194 {
            assert_eq!(answer(&packet[..length]), None);
        }
        assert_eq!(answer(QUESTION), None);
    }

    #[test]
    fn everyone_in_each_network_is_asked() {
        let hex = |of: [u8; 4]| format!("{:08X}", u32::from_ne_bytes(of));
        let line = |network, through, mask| {
            let [network, through, mask] = [network, through, mask].map(hex);
            format!("eth0 {network} {through} 0001 0 0 0 {mask} 0 0 0\n")
        };
        let table = [
            "Iface Destination Gateway Flags RefCnt Use Metric Mask MTU Window IRTT\n".to_string(),
            line([0, 0, 0, 0], [192, 168, 1, 1], [0, 0, 0, 0]),
            line([192, 168, 1, 0], [0, 0, 0, 0], [255, 255, 255, 0]),
            line([2, 0, 0, 0], [0, 0, 0, 0], [255, 0, 0, 0]),
            line([10, 1, 0, 0], [192, 168, 1, 9], [255, 255, 0, 0]),
            line([10, 9, 9, 9], [0, 0, 0, 0], [255, 255, 255, 255]),
        ];
        let everyone = in_networks(&table.concat());
        let everyone: Vec<_> = everyone.iter().map(Ipv4Addr::to_string).collect();
        assert_eq!(everyone, ["2.255.255.255", "192.168.1.255"]);
        assert!(in_networks("").is_empty());
    }

    /// LIGHT-06: a device takes light from its answer on, until it has not answered for a while.
    #[test]
    fn a_device_takes_light_while_it_answers() {
        let device = UdpSocket::bind("127.0.0.1:0").unwrap();
        device
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let ports = Ports {
            here: SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0),
            there: device.local_addr().unwrap().port(),
            only: Some(Ipv4Addr::LOCALHOST),
        };
        let at = Duration::from_millis;
        let mut nodes = Nodes::begin(ports, at(0)).unwrap();
        let mut packet = [0; LONGEST];
        let asker = device.recv_from(&mut packet).unwrap().1;
        assert_eq!(nodes.takers(0x125, at(0)), None);
        nodes.goes_on(at(2999)).unwrap();
        assert_eq!(nodes.takers(0x125, at(2999)), None);
        assert_eq!(nodes.takers(0x125, at(3000)), Some(vec![]));

        let to = SocketAddrV4::new(Ipv4Addr::LOCALHOST, ports.there);
        for part in [1, 2] {
            device.send_to(&answered(part), asker).unwrap();
        }
        while nodes.answers.len() < 2 {
            nodes.goes_on(at(3000)).unwrap();
        }
        assert_eq!(nodes.takers(0x125, at(3000)), Some(vec![to]));
        assert_eq!(nodes.takers(0x126, at(3000)), Some(vec![]));
        nodes.goes_on(at(12_999)).unwrap();
        assert_eq!(nodes.takers(0x125, at(12_999)), Some(vec![to]));
        nodes.goes_on(at(13_000)).unwrap();
        assert_eq!(nodes.takers(0x125, at(13_000)), Some(vec![]));
        // It was asked again and again, and not at each of the calls.
        device.set_nonblocking(true).unwrap();
        std::thread::sleep(at(50));
        let asked = std::iter::from_fn(|| device.recv_from(&mut packet).ok()).count();
        assert_eq!(asked, 2);
    }
}
