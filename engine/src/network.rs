//! The devices of a program that plays which the engine opens itself: messages of OSC that come in or go out, and
//! light that goes out as sACN or Art-Net, all over UDP and IPv4; lines of text at a serial port; and the keyboard of a
//! window. What the others deliver only lines say.
//!
//! A device that cannot be opened is gone for the program (DEVICE-52) until a later attempt succeeds, and the
//! program goes on without it (DEVICE-60). Over a swap one stays open whose declaration opens the same
//! (DEVICE-54).

use std::cell::OnceCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

use crate::Value;
use crate::command::{State, Told, in_part};
use crate::dmx::{Levels, Protocol, Sender, Universe};
use crate::inlet::Ears;
use crate::keys::{Held, Stroke};
use crate::last::Beside;
use crate::leaf::text_of;
use crate::light::Falls;
use crate::message::written;
use crate::named::Named;
use crate::nodes::{ASKS, Nodes, Ports};
use crate::osc::{self, Argument, Message};
use crate::pen::{self, Drawn, Hand};
use crate::play::{Incoming, Peripheral, Sent};
use crate::project::Project;
use crate::serial::{Opening, Port};
use crate::touch::{self, Fingers, Touched};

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

/// How long after the light that the program gave last it goes on without the program.
const LATE: Duration = Duration::from_millis(100);

/// The devices of a program that plays.
pub(crate) struct Network {
    begun: Instant,
    devices: Vec<Open>,
    /// Who takes light as Art-Net, as long as a device of the program goes to whoever does.
    nodes: Option<Nodes>,
    ports: Ports,
    ears: Ears<Stroke>,
    skin: Ears<Touched>,
    mouse: Ears<Drawn>,
    /// The number of the next stroke of the mouse, which is the same for every `Pen` (SRC-05, SRC-32). Where the first one
    /// begins is drawn by lot, so that a picture that a program has kept from another evening holds none of the same.
    next_stroke: i32,
    /// The device and the address of the messages that no entry took or that did not go out; without one, a packet
    /// that was no message.
    missed: HashSet<(String, Option<String>)>,
    /// The devices that went away with the tick of `show` that begins.
    gone: Vec<String>,
    light: Light,
    /// What there is to tell of the light that went on while the program did not compute.
    untold: Vec<Told>,
    /// Whether a program performs, which hears that.
    performs: bool,
    /// Who sends the last light where all of this is broken off: from the first light on, if there can be someone.
    beside: OnceCell<Option<Beside>>,
}

/// The light, as the program gave it last.
#[derive(Default)]
struct Light {
    /// When that was, or when the show began.
    at: Duration,
    /// Where the channels of each device stood then, without what a lamp falls back to. One that is not in there was
    /// opened since and gets nothing yet.
    levels: HashMap<String, Levels>,
    /// The lamps of the program, each with when something new came for it last.
    falls: Vec<(Falls, Duration)>,
    /// How often each lamp of the show was given something, and since when that is so: also those that the program does
    /// not have any more, as another version may bring them back.
    given: HashMap<(String, String), (u64, Duration)>,
    /// When the show began, which counts where nothing has come (FALLBACK-05).
    begun: Duration,
}

impl Light {
    /// Where the channels of a device stand; none where nothing is known of them.
    fn levels(&self, device: &str, now: Duration) -> Option<Levels> {
        let mut levels = *self.levels.get(device)?;
        for (of, since) in self.falls.iter().filter(|(of, _)| of.device == device) {
            of.stand(now.saturating_sub(*since), &mut levels);
        }
        Some(levels)
    }

    /// Where they stand once nobody sends to them any more: a lamp with a chain at its last step, and one without at what
    /// came last (FALLBACK-19).
    fn last_levels(&self, device: &str) -> Option<Levels> {
        let mut levels = *self.levels.get(device)?;
        for (of, _) in self.falls.iter().filter(|(of, _)| of.device == device) {
            of.end(&mut levels);
        }
        Some(levels)
    }
}

/// A device, open or not.
struct Open {
    of: Peripheral,
    /// What opens it, or why nothing does.
    plan: Result<Plan, String>,
    link: Option<Link>,
    /// What the mouse of the window draws for it, if it is a `Pen` (SRC-30): it stays closed meanwhile (SRC-35).
    hand: Option<Hand>,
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
    /// The fingers on the picture.
    Fingers(Fingers),
}

/// How a device is opened.
enum Plan {
    /// Messages of OSC come in on this port.
    Osc(u16),
    /// Messages of OSC go out to there.
    Messages(SocketAddrV4),
    /// Light goes out to there. The packets are counted on when the device is opened again.
    Light(Box<Universe>, To),
    /// Lines of text come in and go out at the first serial port that this means, so many bits a second.
    Serial(Named, u32),
    /// What happens to the keys comes in from the window.
    Keys,
    /// The fingers on the picture of the window come in, or only those on the picture of the output of this name.
    Fingers(Option<String>),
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

/// A number that is as good as drawn by lot.
pub(crate) fn drawn_by_lot() -> i32 {
    RandomState::new().hash_one(0) as i32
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
            skin: Ears::default(),
            mouse: Ears::default(),
            next_stroke: pen::after(drawn_by_lot()),
            missed: HashSet::new(),
            gone: Vec::new(),
            light: Light::default(),
            untold: Vec::new(),
            performs: false,
            beside: OnceCell::new(),
        }
    }
}

impl Network {
    /// Another program performs from now on, in a window or without one.
    pub(crate) fn begins(&mut self, project: &Project) {
        self.ears = Ears::of(project.keyboard().map(|of| of.0.clone()));
        self.skin = Ears::of(project.touch_screen().map(|of| of.0.clone()));
        self.mouse = Ears::of(project.mouse().map(|of| of.0.clone()));
        self.missed.clear();
        self.gone.clear();
        self.performs = true;
        for open in &mut self.devices {
            open.is_there = true;
            open.is_told = false;
        }
    }

    /// The program has performed. Its lamps shine on, and what becomes of them nobody hears.
    pub(crate) fn ends(&mut self) {
        self.ears = Ears::default();
        self.skin = Ears::default();
        self.mouse = Ears::default();
        self.performs = false;
        self.untold.clear();
        let shines = |open: &Open| matches!(open.plan, Ok(Plan::Light(..)));
        self.devices.retain(shines);
    }

    /// The show begins now, with every channel at 0 (DEVICE-88). Until then the light of the program before goes on.
    pub(crate) fn show_begins(&mut self) {
        let now = self.begun.elapsed();
        let names = self.devices.iter().map(|open| open.of.name.clone());
        self.light = Light {
            at: now,
            levels: names.map(|name| (name, [0; 512])).collect(),
            begun: now,
            ..Light::default()
        };
    }

    /// Opens the devices of a program, and closes those that it no longer has. Says of each that has changed how it is,
    /// unless it takes a while to open.
    pub(crate) fn opens(&mut self, devices: &[Peripheral]) -> Vec<Told> {
        // What a program does not say enough of it does not have to read as one that is missing (W-HINWEIS-23).
        let is_in_a_window = [
            self.ears.are_there(),
            self.skin.are_there(),
            self.mouse.are_there(),
        ];
        let planned = |of: &Peripheral| Plan::of(of, is_in_a_window).filter(|_| of.is_set_up);
        let mut before = std::mem::take(&mut self.devices);
        let names = before.iter().map(|open| &open.of.name);
        let closed = names.filter(|&name| {
            let mut devices = devices.iter();
            devices.all(|of| of.name != *name || planned(of).is_none())
        });
        let closed = closed.map(|name| is_now(name, State::Closed));
        // What became of the devices until now stands before that.
        let mut told: Vec<_> = std::mem::take(&mut self.untold);
        told.extend(closed);
        let plans: Vec<Plan> = devices
            .iter()
            .filter_map(planned)
            .filter_map(Result::ok)
            .collect();
        // The mouse goes on drawing where the program says something else of a `Pen`.
        let mut hands = HashMap::new();
        for mut open in before.extract_if(.., |open| !devices.contains(&open.of)) {
            // Nobody else is there to put these lamps out (FALLBACK-20).
            if !plans.iter().any(|plan| plan.lights_the_same(&open.plan)) {
                open.lets_go(&self.light, self.begun.elapsed());
            }
            if let Some(Some(beside)) = self.beside.get_mut() {
                beside.hears(&open.of.name, &Vec::new());
            }
            if let Some(hand) = open.hand.take() {
                hands.insert(open.of.name.clone(), hand);
            }
        }
        self.missed.clear();
        for of in devices {
            if let Some(stays) = before.iter().position(|open| open.of == *of) {
                let mut open = before.swap_remove(stays);
                let is_news = open.is_open() && !open.is_told;
                let state = is_news.then(|| State::Open(open.says()));
                told.extend(state.and_then(|state| open.tells(state)));
                self.devices.push(open);
                continue;
            }
            let Some(plan) = planned(of) else {
                continue;
            };
            // What one of this name showed before went elsewhere.
            self.light.levels.remove(&of.name);
            let has_a_hand = of.kind == "Pen" && self.mouse.are_there();
            let hand = has_a_hand.then(|| match hands.remove(&of.name) {
                Some(hand) => hand.goes_on(of),
                None => Hand::of(of),
            });
            let mut open = Open {
                of: of.clone(),
                plan,
                link: None,
                hand,
                again: Duration::ZERO,
                // Where the one before went away with this tick, the program has heard that of this one.
                is_there: !self.gone.contains(&of.name),
                is_told: false,
            };
            let state = open.opens(self.begun.elapsed(), &mut self.nodes, self.ports);
            told.extend(state.and_then(|state| open.tells(state)));
            self.devices.push(open);
        }
        if !self.devices.iter().any(Open::asks) {
            self.nodes = None;
        }
        told
    }

    /// Whether one is still being opened of which nothing was told.
    pub(crate) fn is_opening(&self) -> bool {
        let is_opening = |open: &Open| !open.is_told && matches!(open.link, Some(Link::Opening(_)));
        self.devices.iter().any(is_opening)
    }

    /// What there is to tell of those that were being opened.
    pub(crate) fn are_opened(&mut self) -> Vec<Told> {
        let opening = self.devices.iter_mut().filter(|open| !open.is_told);
        let told = opening.filter_map(|open| {
            let state = open.is_opened()?;
            open.tells(state)
        });
        told.collect()
    }

    /// Whether light goes out from here.
    pub(crate) fn has_lamps(&self) -> bool {
        let mut devices = self.devices.iter();
        devices.any(|open| matches!(open.plan, Ok(Plan::Light(..))))
    }

    /// What has come in since the last tick, and what there is to tell of the devices.
    pub(crate) fn comes_in(&mut self) -> (Vec<Incoming>, Vec<Told>) {
        let now = self.begun.elapsed();
        let (mut incoming, mut told) = (Vec::new(), std::mem::take(&mut self.untold));
        self.gone.clear();
        told.extend(self.asks(now));
        let mut links = self.devices.iter().filter_map(|open| open.link.as_ref());
        let has_a_keyboard = links.clone().any(|link| matches!(link, Link::Keys(_)));
        let strokes = self.ears.hear(has_a_keyboard);
        let has_a_screen = links.any(|link| matches!(link, Link::Fingers(_)));
        let touched = self.skin.hear(has_a_screen);
        let drawn = self
            .mouse
            .hear(self.devices.iter().any(|open| open.hand.is_some()));
        for open in &mut self.devices {
            while let Some(state) = open.is_opened() {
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
                (Some(Link::Fingers(fingers)), Ok(Plan::Fingers(output))) => {
                    let come = fingers.hear(name, output.as_deref(), &touched);
                    Some(Ok((come, None)))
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
                None => told.extend(open.opens_again(now, &mut self.nodes, self.ports)),
            }
            incoming.extend(open.turns(&mut self.gone));
            if let Some(hand) = &mut open.hand {
                let pieces = hand.hears(&drawn, self.next_stroke, now).into_iter();
                incoming.extend(pieces.map(|of| Incoming::Draws(open.of.name.clone(), of)));
            }
        }
        let begun = drawn.iter().filter(|of| matches!(of, Drawn::Down(_)));
        self.next_stroke = begun.fold(self.next_stroke, |number, _| pen::after(number));
        (incoming, told)
    }

    /// Asks who takes light as Art-Net, and hears who answers; says to whom it goes now where that is different.
    fn asks(&mut self, now: Duration) -> Vec<Told> {
        let nodes = self.nodes.as_mut();
        let lost = nodes.and_then(|nodes| nodes.goes_on(now).err());
        if lost.is_some() {
            self.nodes = None;
        }
        let nodes = self.nodes.as_ref();
        let asking = self.devices.iter_mut();
        let asking = asking.filter(|open| open.link.is_some() && open.asks());
        let told = asking.filter_map(|open| {
            let state = match &lost {
                Some(problem) => {
                    open.closes(now);
                    State::Gone(problem.to_string())
                }
                None => open.goes_to_whom_answers(nodes?, now)?,
            };
            Some(is_now(&open.of.name, state))
        });
        told.collect()
    }

    /// The program has these lamps from now on, and no others. What was given to one of them counts from now, unless
    /// that was so before.
    pub(crate) fn falls_back(&mut self, lamps: Vec<Falls>) {
        let now = self.begun.elapsed();
        let Light { given, begun, .. } = &mut self.light;
        let falls = lamps.into_iter().map(|of| {
            let lamp = (of.device.clone(), of.entry.clone());
            let (count, since) = given.entry(lamp).or_insert((0, *begun));
            if *count != of.given {
                (*count, *since) = (of.given, now);
            }
            let since = *since;
            (of, since)
        });
        self.light.falls = falls.collect();
    }

    /// The program has given these lamps something, or has not, and lets them stand so. Both come at once: whoever keeps the
    /// light would else show the one without the other.
    pub(crate) fn gives(&mut self, lamps: Vec<Falls>, lights: &[(&str, Levels)]) -> Vec<Told> {
        self.falls_back(lamps);
        self.shines(lights)
    }

    /// Lets the lamps stand so, but for what they fall back to, and sends the light that is due; says of a device that
    /// it cannot be sent to. Of two with one name the first counts.
    fn shines(&mut self, lights: &[(&str, Levels)]) -> Vec<Told> {
        self.light.at = self.begun.elapsed();
        let lights = lights.iter().rev();
        self.light.levels = lights
            .map(|(name, levels)| (name.to_string(), *levels))
            .collect();
        self.sends_light()
    }

    /// Lets the light go on where the program has given none for a while (FALLBACK-04).
    pub(crate) fn goes_on(&mut self) {
        let now = self.begun.elapsed();
        if now < self.light.at + LATE {
            return;
        }
        let mut told = self.asks(now);
        for open in &mut self.devices {
            if matches!(open.plan, Ok(Plan::Light(..))) {
                told.extend(open.opens_again(now, &mut self.nodes, self.ports));
            }
        }
        told.extend(self.sends_light());
        if !self.performs {
            return;
        }
        for of in told {
            // How a device is counts, not how often it changed while nobody heard of it.
            if let Told::Device { name, .. } = &of {
                let is_it = |of: &Told| matches!(of, Told::Device { name: of, .. } if of == name);
                self.untold.retain(|of| !is_it(of));
            }
            self.untold.push(of);
        }
    }

    fn sends_light(&mut self) -> Vec<Told> {
        let now = self.begun.elapsed();
        let mut told = Vec::new();
        for open in &mut self.devices {
            let (Some(Link::Socket(socket)), Ok(Plan::Light(universe, to))) =
                (&open.link, &mut open.plan)
            else {
                continue;
            };
            let name = &open.of.name;
            let Some(levels) = self.light.levels(name, now) else {
                continue;
            };
            if universe.due(&levels) > now {
                continue;
            }
            let packet = universe.packet(&levels, now);
            self.beside.get_or_init(Beside::begin);
            if let Some(Some(beside)) = self.beside.get_mut()
                && let Some(last) = self.light.last_levels(name)
            {
                let mut universe = universe.clone();
                let packets = [vec![universe.packet(&last, now)], universe.ends()].concat();
                let to = to.all().iter();
                let packets = to.flat_map(|to| packets.iter().map(|of| (*to, of.clone())));
                beside.hears(name, &packets.collect());
            }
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

    /// Tries once more to open it where it is closed and that is due. Says what there is to tell of it.
    fn opens_again(
        &mut self,
        now: Duration,
        nodes: &mut Option<Nodes>,
        ports: Ports,
    ) -> Option<Told> {
        let is_due = self.link.is_none() && now >= self.again && self.plan.is_ok();
        let state = is_due.then(|| self.opens(now, nodes, ports)).flatten();
        state.and_then(|state| self.tells(state))
    }

    /// Lets its lamps stand as they are to once nobody sends to them any more, if it sends to some.
    fn lets_go(&mut self, light: &Light, now: Duration) {
        let last = light.last_levels(&self.of.name);
        if let (Some(Link::Socket(socket)), Ok(Plan::Light(universe, to)), Some(levels)) =
            (&self.link, &mut self.plan, last)
        {
            let packet = universe.packet(&levels, now);
            for &address in to.all() {
                // Nobody is left to hear that it did not get there.
                let _ = sent(socket, address, &packet);
            }
        }
    }

    /// What it is: a port with the name by which it was opened, everything else as it is to be opened.
    fn says(&self) -> String {
        match (&self.plan, &self.link) {
            (Ok(Plan::Serial(_, baud)), Some(Link::Port(port))) => port_at(&port.name, *baud),
            (Ok(plan), _) => plan.says(),
            (Err(_), _) => String::new(),
        }
    }

    fn is_open(&self) -> bool {
        matches!(
            self.link,
            Some(Link::Socket(_) | Link::Port(_) | Link::Keys(_) | Link::Fingers(_))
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

    /// How it is now, if it is one that takes a while to open and there is something new.
    fn is_opened(&mut self) -> Option<State> {
        let Some(Link::Opening(opening)) = &self.link else {
            return None;
        };
        let opened = opening.hears()?;
        Some(match opened {
            Ok(port) => {
                self.link = Some(Link::Port(Box::new(port)));
                State::Open(self.says())
            }
            Err(problem) => State::Gone(format!("{}: {problem}", self.says())),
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

/// The lamps stand as they are to once `play` ends (FALLBACK-19).
impl Drop for Network {
    fn drop(&mut self) {
        let now = self.begun.elapsed();
        for open in &mut self.devices {
            open.lets_go(&self.light, now);
        }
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
    fn of(
        device: &Peripheral,
        [has_keys, has_a_screen, has_a_mouse]: [bool; 3],
    ) -> Option<Result<Plan, String>> {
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
            "Keyboard" => {
                let is_there = Plan::is_of_the_window(device, "keyboard", has_keys);
                Some(is_there.map(|()| Plan::Keys))
            }
            "Touch" => {
                let is_there = Plan::is_of_the_window(device, "touch screen", has_a_screen);
                Some(is_there.map(|()| Plan::Fingers(touch::output(device))))
            }
            "Pen" => Some(Err(match has_a_mouse {
                true if pen::is_misread(device) => format!(
                    "the engine does not open a tablet yet: the mouse draws on the picture, as without `:fit`, since only \
                     `(FitCurve :tolerance e)` with a number for `e` counts here and not `{}`",
                    device.options[":fit"]
                ),
                true => "the engine does not open a tablet yet: the mouse draws on the picture"
                    .to_string(),
                false => format!(
                    "the engine does not open a tablet yet, and the mouse draws only where the program performs in a \
                     window: here lines `{} pen` say what it delivers",
                    device.name
                ),
            })),
            // For the sensor of a `Tracker` it has nothing yet (TRACK-03 to TRACK-06).
            "Gpio" | "Tracker" => Some(Err(format!(
                "the engine does not open a {} itself: the line `{} :back` says that it is there, and then \
                 lines say what it delivers",
                device.kind, device.name
            ))),
            _ => None,
        }
    }

    /// Whether a device is there that belongs to the window, which has one of the kind or none.
    fn is_of_the_window(device: &Peripheral, what: &str, is_there: bool) -> Result<(), String> {
        let named = device.options.get(":device").map(String::as_str);
        // It is the first of its kind (PLUG-04).
        let is_the_first = |named: &str| Named::read(named) == Some(Named::Number(Some(0)));
        match named.filter(|named| *named != ":default" && !is_the_first(named)) {
            _ if !is_there => Err(format!(
                "a {} is there where the program performs in a window; here the line `{} :back` says that it is there, \
                 and then lines say what it delivers",
                device.kind, device.name
            )),
            None => Ok(()),
            Some(other) => Err(format!(
                ":device {other}: the window does not tell one {what} from another"
            )),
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
        let port = Named::read(written)
            .ok_or_else(|| format!(":device {written} is no name of a serial port"))?;
        let baud = option(":baud").unwrap_or_default();
        let rate = baud.parse().ok().filter(|&baud| baud > 0);
        let rate = rate.ok_or_else(|| format!(":baud {baud} is no number of bits a second"))?;
        Ok(Plan::Serial(port, rate))
    }

    /// What it is open through. The devices that send to whoever answers share one, on which the answers come in.
    fn link(&self, now: Duration, nodes: &mut Option<Nodes>, ports: Ports) -> io::Result<Link> {
        Ok(Link::Socket(match self {
            Plan::Osc(port) => {
                let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, *port))?;
                socket.set_nonblocking(true)?;
                socket
            }
            Plan::Serial(named, baud) => {
                return Ok(Link::Opening(Opening::begin(named, *baud)));
            }
            Plan::Keys => return Ok(Link::Keys(Held::default())),
            Plan::Fingers(_) => return Ok(Link::Fingers(Fingers::default())),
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

    /// Whether light goes out as from the other one: to the same universe, and not only to somewhere else.
    fn lights_the_same(&self, other: &Result<Plan, String>) -> bool {
        let (Plan::Light(universe, to), Ok(Plan::Light(of, there))) = (self, other) else {
            return false;
        };
        let is_elsewhere = matches!((to, there), (To::This(to), To::This(there)) if to != there);
        universe.is_the_same(of) && !is_elsewhere
    }

    fn says(&self) -> String {
        match self {
            Plan::Osc(port) => format!("OSC on port {port}"),
            Plan::Messages(to) => format!("OSC to {to}"),
            Plan::Keys => "the keyboard of the window".to_string(),
            Plan::Fingers(None) => "the picture of the window".to_string(),
            Plan::Fingers(Some(output)) => format!("the picture of {output} in the window"),
            Plan::Serial(Named::By(name), baud) => port_at(name, *baud),
            Plan::Serial(Named::Number(Some(k)), baud) => port_at(&format!("number {k}"), *baud),
            Plan::Serial(Named::Number(None), baud) => port_at("of that number", *baud),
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

fn port_at(name: &str, baud: u32) -> String {
    format!("the serial port {name} at {baud} baud")
}

/// The address behind `:address`: four numbers, and no name that a server would have to be asked for.
fn address(written: &str) -> Result<Ipv4Addr, String> {
    let address = text_of(written).and_then(|text| text.parse().ok());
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
    use std::net::SocketAddr;

    use super::*;
    use crate::project::File;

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
            has_a_wall_time: false,
            goes_by_the_clock: false,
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
            has_a_wall_time: false,
            goes_by_the_clock: false,
        };
        let mut network = Network::default();
        network.opens(&[device("a")]);
        assert!(matches!(network.comes_in().0[..], [Incoming::Gone(_)]));
        drop(taken);
        network.opens(&[device("b")]);
        assert!(matches!(network.comes_in().0[..], [Incoming::Back(_)]));
        assert!(network.comes_in().0.is_empty());
    }

    /// LIGHT-01 to LIGHT-04, LIGHT-06: `:protocol` says how light goes out, and without an address it goes to more
    /// than one.
    #[test]
    fn light_says_how_it_goes_out_and_to_whom() {
        let plan = |more: &[(&str, &str)]| match Plan::of(&light(more), [false; 3]).unwrap() {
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
        assert!(open.is_err(), "LIGHT-07 knows two words");
    }

    /// A device on this computer that takes light as Art-Net, a network that has asked it, and from where.
    fn asked() -> (UdpSocket, Network, SocketAddr) {
        let device = UdpSocket::bind("127.0.0.1:0").unwrap();
        device
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut network = Network::default();
        network.ports = Ports {
            here: "127.0.0.1:0".parse().unwrap(),
            there: device.local_addr().unwrap().port(),
            only: Some([127, 0, 0, 1].into()),
        };
        let file = File {
            name: "a.fuga".to_string(),
            text: String::new(),
        };
        network.begins(&Project::new(file, Vec::new()).unwrap());
        let told = network.opens(&[light(&[(":protocol", ":art-net")])]);
        assert!(matches!(
            &told[..],
            [Told::Device {
                state: State::Open(_),
                ..
            }]
        ));
        let (length, asker) = device.recv_from(&mut [0; 600]).unwrap();
        assert_eq!(length, 14);
        (device, network, asker)
    }

    /// It answers that it takes universe 1.
    fn answers(device: &UdpSocket, asker: SocketAddr) {
        let mut answer = [0; 239];
        answer[..10].copy_from_slice(b"Art-Net\0\x00\x21");
        (answer[174], answer[190]) = (0x80, 1);
        device.send_to(&answer, asker).unwrap();
    }

    /// FALLBACK-04, LIGHT-06: also while the program does not compute the devices are asked and heard, and it hears
    /// afterwards what became of them; once it has ended nobody does.
    #[test]
    fn light_goes_to_the_devices_that_answer_while_a_program_hangs() {
        let mut packet = [0; 600];
        for has_ended in [false, true] {
            let (device, mut network, asker) = asked();
            assert!(network.shines(&[("s", [2; 512])]).is_empty());
            if has_ended {
                network.ends();
            }
            std::thread::sleep(LATE);
            answers(&device, asker);
            device
                .set_read_timeout(Some(Duration::from_millis(10)))
                .unwrap();
            let begun = Instant::now();
            while device.recv_from(&mut packet).is_err() {
                assert!(begun.elapsed() < Duration::from_secs(5));
                network.goes_on();
            }
            assert_eq!(packet[18..530], [2; 512]);
            let told = std::mem::take(&mut network.untold);
            assert_eq!(told.len(), usize::from(!has_ended), "{told:?}");
        }
    }

    /// What became of a device while the program hung stands before that a new version does not have it.
    #[test]
    fn a_device_that_is_closed_is_not_told_of_afterwards() {
        let (device, mut network, asker) = asked();
        assert!(network.shines(&[("s", [2; 512])]).is_empty());
        std::thread::sleep(LATE);
        answers(&device, asker);
        let begun = Instant::now();
        while network.untold.is_empty() {
            assert!(begun.elapsed() < Duration::from_secs(5));
            network.goes_on();
        }
        let told = network.opens(&[]);
        let states: Vec<_> = told
            .iter()
            .map(|of| match of {
                Told::Device { state, .. } => state,
                of => panic!("{of:?}"),
            })
            .collect();
        assert!(matches!(states[..], [State::Open(_), State::Closed]));
        assert!(network.comes_in().1.is_empty());
    }

    /// LIGHT-06: Art-Net without an address goes to a device once it has answered that it takes the universe.
    #[test]
    fn light_goes_to_the_devices_that_answer() {
        let (device, mut network, asker) = asked();
        let mut packet = [0; 600];
        // Nobody has answered, so nothing goes out, however often the light stays as it is.
        for _ in 0..5 {
            assert!(network.shines(&[("s", [2; 512])]).is_empty());
            std::thread::sleep(Duration::from_millis(30));
        }

        answers(&device, asker);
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
        network.opens(&[]);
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

    /// Each sender of light has a number of its own, and the bits stand in it that say that it was drawn by lot (RFC 9562).
    #[test]
    fn no_two_senders_have_one_number() {
        let numbers: Vec<[u8; 16]> = (0..64).map(|_| drawn()).collect();
        let others: HashSet<[u8; 16]> = numbers.iter().copied().collect();
        assert_eq!(others.len(), numbers.len());
        for number in &numbers {
            assert_eq!((number[6] >> 4, number[8] >> 6), (4, 2), "{number:?}");
        }
        // The other bits are drawn: none of them stands so in all numbers.
        let all = |with: fn(u8, u8) -> u8| {
            let both = |a: [u8; 16], b: &[u8; 16]| std::array::from_fn(|k| with(a[k], b[k]));
            numbers.iter().fold(numbers[0], both)
        };
        let mut drawn = [0xff; 16];
        (drawn[6], drawn[8]) = (0x0f, 0x3f);
        let (always, ever) = (all(|a, b| a & b), all(|a, b| a | b));
        for (k, drawn) in drawn.into_iter().enumerate() {
            assert_eq!((always[k] & drawn, ever[k] & drawn), (0, drawn), "{k}");
            let is_another = |l: usize| numbers.iter().any(|of| of[k] != of[l]);
            assert!((0..k).all(is_another), "{k} is drawn once more");
        }
    }
}
