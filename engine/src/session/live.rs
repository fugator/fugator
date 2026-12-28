//! A run that goes on in time: before each tick of the island `show` the host says what has come in, and
//! between two it can bring another version of the program.

use std::collections::{BTreeMap, HashSet};
use std::ops::ControlFlow;

use super::{Given, Out, Running, Session, Ticked, Told, Version};
use crate::desk::Source;
use crate::device::{self, Declaration, Ports, Shows};
use crate::dmx::Levels;
use crate::island::{Clock, SECOND};
use crate::kept::{Kept, Unfit};
use crate::kernel::By;
use crate::medium::Look;
use crate::module::as_written;
use crate::play::{
    self, Change, Computed, Head, Held, Host, Incoming, Peripheral, Seen, Sent, Unreadable, lasts,
};
use crate::scope::{Declared, Parts, Role, declared_name};
use crate::source::Show;
use crate::{Civil, Finding, Outcome, Stopped};

/// Reads and checks a program, with the version it is to come after, and gives it with its findings; or
/// says what the engine says to it.
pub(crate) type Loads<'l, 'v> =
    &'l mut dyn FnMut(String, Option<&Version<'v>>) -> Result<(Version<'v>, Vec<Finding>), Outcome>;

/// Judges what has come in for this tick of `show` and lets the island take it.
pub(crate) type Takes<'t> = &'t mut dyn FnMut(&Version<'_>, &mut Show, u64, &Incoming) -> Judged;

/// What became of something that has come in.
pub(crate) enum Judged {
    /// It says these lines, and each was taken or not, for this reason.
    Lines(Vec<(String, Result<(), &'static str>)>),
    /// The same for what stands in the file of a source, and why it cannot be read, if it cannot.
    File(
        Vec<(String, Result<(), &'static str>)>,
        Result<(), Unreadable>,
    ),
    /// A message that no entry of its device takes.
    PassesBy,
}

/// The clock of the slowest island for which the run keeps what it could read if a version to come
/// brought it, also with an `:offset` of one of its ticks. For any other one, and where there is no room
/// for that, a swap looks whether something is missing.
const SLOWEST: Clock = Clock::raster(1);

/// A version that has passed the checker and waits for the next tick of `main` after its files have been read.
struct Waiting<'v> {
    version: Version<'v>,
    findings: Vec<Finding>,
    confirm: bool,
    /// The sources that it reads anew, and what stands in their files, once that has been read.
    sources: Vec<Peripheral>,
    loaded: Option<Vec<Incoming>>,
}

/// Computes a program without an error until the host ends the run: with each tick of `show` every
/// tick that begins before the next one. A version that the host brings then takes the place of the one
/// that plays before the next tick of `main`; what comes in with that tick is for the new one.
pub(crate) fn play<'v>(
    mut version: Version<'v>,
    mut by: By<'_>,
    host: &mut dyn Host,
    loads: Loads<'_, 'v>,
    takes: Takes<'_>,
) -> Result<(), Stopped> {
    let mut kept = Kept::of(host.kept());
    let session = Session::begin(&version, kept.run(), 0, true);
    let mut session = session.map_err(|reason| version.stopped(reason))?;
    let found = begins_with(&kept, &mut session, &mut version, host);
    let found = found.map_err(|reason| version.stopped(reason))?;
    let falls = session.lights.fall_as(&mut version);
    falls.map_err(|reason| version.stopped(reason))?;
    host.loads(&version.sources(None));
    let mut loaded = host.loaded(true).unwrap_or_default();
    host.opens(&version.peripherals());
    host.falls_back(session.lights.falls());
    for (file, why) in kept.unreadable() {
        host.cannot_take(file, why);
    }
    for (stored, file) in kept.unread(&version) {
        host.leaves(&stored, &file);
    }
    let mut forgotten = HashSet::new();
    version.is_told_what_stays(found, &mut forgotten, host);
    let mut waiting: Option<Waiting<'v>> = None;
    let mut k = 0;
    while let Some(come) = host.comes_in(k) {
        let incoming = with_loaded(std::mem::take(&mut loaded), come);
        let end = Clock::SHOW.begins(k + 1);
        let mut take = |session: &mut Session, version: &Version<'_>, incoming: &[Incoming]| {
            if !incoming.is_empty() {
                let islands: Vec<_> = session.running.iter().map(Running::reads).collect();
                let room = session.post.room(&version.scoped.outside, &islands);
                session.show.has_room(room);
            }
            let show = &mut session.show;
            let judged = incoming.iter().map(|of| takes(version, show, k, of));
            judged.collect::<Vec<Judged>>()
        };
        let tell = |host: &mut dyn Host, incoming: &[Incoming], judged: Vec<Judged>| {
            for (of, judged) in incoming.iter().zip(judged) {
                match (judged, of) {
                    (Judged::Lines(lines), of) => {
                        for (line, judged) in lines {
                            host.judged(k, of, &line, judged);
                        }
                    }
                    (Judged::File(lines, read), of) => {
                        for (line, judged) in lines {
                            host.judged(k, of, &line, judged);
                        }
                        if let Incoming::File(source, contents) = of {
                            host.reads(source, contents, read);
                        }
                    }
                    (Judged::PassesBy, Incoming::Message(device, message)) => {
                        host.passes_by(device, message);
                    }
                    (Judged::PassesBy, Incoming::Words(device, line)) => {
                        host.leaves_out(device, line);
                    }
                    (Judged::PassesBy, _) => {}
                }
            }
        };
        let mut given = None;
        let is_with_main = k > 0 && session.now() == Clock::SHOW.begins(k);
        let mut is_loaded = |new: &mut Waiting<'_>| {
            new.loaded = new.loaded.take().or_else(|| host.loaded(false));
            new.loaded.is_some()
        };
        if let Some(mut new) = waiting.take_if(|new| is_with_main && is_loaded(new)) {
            // What still came of the file that a source of this name read before is none of its content, and what still
            // came from a device or that it is gone says nothing of the one that is opened anew in its place
            // (DEVICE-54).
            let is_read_anew = |name: &str| new.sources.iter().any(|source| source.name == name);
            let is_opened_anew = |name: &str| {
                let [old, now] = [&version, &new.version].map(|version| {
                    let mut all = version.peripherals().into_iter();
                    all.find(|of| of.name == name)
                });
                let is_same = |old: &Peripheral, now: &Peripheral| {
                    old.kind == now.kind && old.options == now.options
                };
                !old.zip(now).is_some_and(|(old, now)| is_same(&old, &now))
            };
            let is_of_the_one_before = |of: &Incoming| match of {
                Incoming::File(name, _) | Incoming::Medium(name, _) => is_read_anew(name),
                Incoming::Gone(name) | Incoming::Back(name) => {
                    is_read_anew(name) || is_opened_anew(name)
                }
                Incoming::Message(name, _)
                | Incoming::Words(name, _)
                | Incoming::Says(name, _)
                | Incoming::Turns(name, ..)
                | Incoming::Picture(name, _)
                | Incoming::Held(name, _) => is_opened_anew(name),
                Incoming::Line(_) | Incoming::Clock(_) => false,
            };
            let come = incoming
                .iter()
                .filter(|of| !is_of_the_one_before(of))
                .cloned();
            let come = with_loaded(new.loaded.unwrap_or_default(), come.collect());
            let swapped = session.swapped([&version, &new.version], new.confirm);
            // Whether the engine can compute it, only its ticks say, and until then the old one could
            // go on.
            let swapped = swapped.and_then(|swapped| {
                let Some(mut after) = swapped else {
                    return Ok(None);
                };
                after.lights.fall_as(&mut new.version)?;
                let found = begins_with(&kept, &mut after, &mut new.version, host)?;
                let judged = take(&mut after, &new.version, &come);
                let given = after.computed(&new.version, end, by.again())?;
                Ok(Some((after, judged, given, found)))
            });
            match swapped {
                Ok(Some((after, judged, computed, found))) => {
                    let change = Change::Swapped {
                        after: session.ticks_of_main(),
                    };
                    host.changed(change, &new.findings);
                    host.opens(&new.version.peripherals());
                    new.version.is_told_what_stays(found, &mut forgotten, host);
                    tell(host, &come, judged);
                    (session, version, given) = (after, new.version, Some(computed));
                }
                Ok(None) => host.changed(Change::Loses, &new.findings),
                Err(reason) => {
                    let at = new.version.stopped(reason).at;
                    let at = at.as_ref();
                    host.changed(Change::Kept { reason, at }, &new.findings);
                }
            }
        }
        let Given { ticks, out } = match given {
            Some(given) => given,
            None => {
                let judged = take(&mut session, &version, &incoming);
                tell(host, &incoming, judged);
                let computed = session.computed(&version, end, by.again());
                computed.map_err(|reason| version.stopped(reason))?
            }
        };
        let files = kept.takes(&version.scoped.outside.stored, &mut session.post.store);
        if !files.is_empty() {
            host.keeps(files);
        }
        if !ticks.is_empty() && host.looks() {
            host.sees(session.seen(&version));
        }
        if !ticks.is_empty() {
            let mut moved = session.show.moved_by_itself(&version);
            moved.iter_mut().for_each(|(_, value)| as_written(value));
            if !moved.is_empty() {
                host.moves(moved);
            }
            let dropped = session.show.dropped(&version);
            if !dropped.is_empty() {
                host.drops(dropped);
            }
        }
        let mut ticks = ticks.into_iter();
        if ticks.try_for_each(|tick| host.gives(crate::as_written(tick))) == ControlFlow::Break(())
        {
            break;
        }
        let devices = &version.scoped.outside.sources.devices;
        let mut asked: Vec<_> = session.post.asked.get_mut().drain().collect();
        asked.sort_unstable();
        host.uses(asked.iter().map(|&of| devices[of].name.as_str()).collect());
        for (of, late) in session.post.stands.get_mut().told() {
            host.lacks(k, &format!("{} {}", devices[of].name, late.line()));
        }
        let lights = session.lights(&version, end - 1);
        host.shines(session.lights.falls(), &lights);
        let Out {
            told,
            ticked,
            heard,
        } = out.unwrap_or_default();
        for (output, tick) in heard {
            host.sounds(&output, tick);
        }
        host.sends(version.sent(told));
        host.computes(version.computed(ticked));
        if waiting.is_none()
            && let Some(new) = host.changes()
        {
            match loads(new.text, Some(&version)) {
                Ok((next, findings)) => {
                    let sources = next.sources(Some(&version));
                    host.loads(&sources);
                    waiting = Some(Waiting {
                        version: next,
                        findings,
                        confirm: new.confirm,
                        loaded: None,
                        sources,
                    });
                }
                Err(Outcome::Stop {
                    reason,
                    findings,
                    at,
                }) => {
                    let (reason, at) = (&reason, at.as_ref());
                    host.changed(Change::Kept { reason, at }, &findings);
                }
                Err(Outcome::Error { findings } | Outcome::Values { findings, .. }) => {
                    host.changed(Change::Wrong, &findings);
                }
            }
        }
        k += 1;
    }
    Ok(())
}

/// What comes in with a tick in the order in which it is judged: a file can show times that the zone of the wall clock
/// makes points of, so that the line that says how this stands goes ahead of what has been loaded.
fn with_loaded(loaded: Vec<Incoming>, come: Vec<Incoming>) -> Vec<Incoming> {
    let (clock, come): (Vec<_>, Vec<_>) = come
        .into_iter()
        .partition(|of| matches!(of, Incoming::Clock(_)));
    [clock, loaded, come].concat()
}

/// Lets the `Stored` of a version begin with what lies in the data folder (STORE-20), and says in which file each has found
/// something, or why the version cannot play with what lies there: another value would be a silent loss (STORE-16).
fn begins_with(
    kept: &Kept,
    session: &mut Session,
    version: &mut Version<'_>,
    host: &mut dyn Host,
) -> Result<Vec<(String, String)>, &'static str> {
    let found = kept.fills(&mut session.post.store, version);
    found.map_err(|unfit| {
        let Unfit {
            node,
            reason,
            file,
            why,
        } = unfit;
        version.scoped.stops_at(node, reason);
        host.cannot_take(&file, &why);
        reason
    })
}

impl Session {
    /// What there is to see in the cells of all islands.
    fn seen(&self, version: &Version<'_>) -> Seen {
        let place = |node: usize| version.tree.nodes()[node].range().start;
        let held = self.running.iter().flat_map(|island| {
            island.cells.states().map(move |mut of| {
                as_written(&mut of.state);
                let taken = of.taken.map(|(line, ticks)| {
                    let since = island.begun.saturating_sub(ticks);
                    let ago = island.clock.time(island.begun) - island.clock.time(since);
                    (place(line), lasts(ago))
                });
                Held {
                    at: place(of.node),
                    state: of.state,
                    time: lasts(of.time.max(0)),
                    taken,
                }
            })
        });
        // Most programs have none, and those cells lie among all others.
        let timelines = &version.scoped.outside.timelines;
        let running = self.running.iter().filter(|_| !timelines.is_empty());
        let heads = running.flat_map(|island| {
            let heads = island.cells.heads(&version.scoped);
            heads.map(|(timeline, time)| Head {
                at: place(timelines[timeline].node),
                time: time as f64 / SECOND as f64,
            })
        });
        Seen {
            states: held.collect(),
            heads: heads.collect(),
        }
    }
}

impl Version<'_> {
    /// Tells the host which `Stored` have found something of a run before, and once for each island that its state is not
    /// kept, though it is to go on after a restart (STORE-22, STORE-24).
    fn is_told_what_stays(
        &self,
        found: Vec<(String, String)>,
        forgotten: &mut HashSet<String>,
        host: &mut dyn Host,
    ) {
        for (stored, file) in found {
            host.finds(&stored, &file);
        }
        for island in &self.scoped.outside.islands {
            if island.resumes(&self.tree) && forgotten.insert(island.name.clone()) {
                host.forgets(&island.name);
            }
        }
    }

    /// The devices of the program, of two with one name the first, and each `Bindings` with a control of MIDI.
    fn peripherals(&self) -> Vec<Peripheral> {
        let devices = self.devices().map(|(_, of)| self.peripheral(of));
        let tops = self.tree.tops().iter();
        let desks = tops.filter_map(|&top| {
            let ("Bindings", name) = declared_name(&self.tree, top)? else {
                return None;
            };
            let turns = |of: &Source| matches!(of, Source::Turns(_));
            self.binds(name).any(turns).then(|| Peripheral {
                name: name.to_string(),
                kind: "Bindings",
                options: BTreeMap::new(),
                is_set_up: true,
                fields: Vec::new(),
                goes_by_the_clock: false,
                has_a_wall_time: false,
            })
        });
        devices.chain(desks).collect()
    }

    /// What the entries of the `Bindings` of this name listen to.
    pub(crate) fn binds(&self, name: &str) -> impl Iterator<Item = &Source> {
        let is_it = |&&top: &&usize| declared_name(&self.tree, top) == Some(("Bindings", name));
        let entries = self.tree.tops().iter().find(is_it);
        let entries = entries.map_or(&[][..], |&top| self.tree.children(top));
        let binds = self.scoped.outside.sources.board.binds.iter();
        let here = binds.filter(|bind| entries.contains(&bind.node));
        here.map(|bind| &bind.source)
    }

    fn peripheral(&self, of: &Declaration) -> Peripheral {
        let takes = of.file.as_ref().filter(|_| of.kind.ports == Ports::Lines);
        let record = takes.and_then(|entry| match entry.declared {
            Declared::Named(record) => Some(&self.scoped.types[record]),
            _ => None,
        });
        let is_a_wall_time = |of: &Declared| *of == Declared::Civil(Civil::WallTime);
        let is_without_a_time = |role: &Role| match role {
            Role::Look {
                look: Look::Texture,
                of: Some(source),
                args,
                on: None,
                ..
            } => args.is_empty() && self.scoped.outside.sources.devices[*source].node == of.node,
            _ => false,
        };
        Peripheral {
            goes_by_the_clock: self.scoped.roles.iter().any(is_without_a_time),
            name: of.name.clone(),
            kind: of.kind.name,
            options: of.opening(&self.tree),
            is_set_up: of.is_set_up(),
            fields: record.map_or_else(Vec::new, |of| of.names.parts.clone()),
            has_a_wall_time: record.is_some_and(|of| match &of.parts {
                Parts::Record(types) => types.iter().any(is_a_wall_time),
                _ => false,
            }),
        }
    }

    /// The sources from files, but for those that go on from the version before (DEVICE-53).
    fn sources(&self, before: Option<&Version<'_>>) -> Vec<Peripheral> {
        // Where nobody can say it, the swap stops.
        let stay = before.and_then(|before| device::stay([before.side(), self.side()]).ok());
        let goes_on = |number: usize| stay.as_ref().is_some_and(|stay| stay[number].is_some());
        let sources = self
            .devices()
            .filter(|&(number, of)| of.is_a_source() && !goes_on(number));
        sources.map(|(_, of)| self.peripheral(of)).collect()
    }

    /// The sources from files, each with the line of its declaration.
    pub(crate) fn sources_and_lines(&self) -> Vec<(u32, Peripheral)> {
        let sources = self.devices().filter(|(_, of)| of.is_a_source());
        let line = |of: &Declaration| self.tree.nodes()[of.node].line;
        sources
            .map(|(_, of)| (line(of), self.peripheral(of)))
            .collect()
    }

    /// What was sent to devices that take messages, each with the name of its device.
    fn sent(&self, told: Vec<Told>) -> Vec<Sent> {
        let sent = told.into_iter().filter_map(|mut of| {
            as_written(&mut of.message);
            Some(Sent {
                device: self.takes_messages(of.sink)?.to_string(),
                island: of.island,
                at: play::lasts(of.leaves),
                wall_clock: of.wall_clock,
                message: of.message,
            })
        });
        sent.collect()
    }

    /// The ticks of the islands, each with the names of the devices for which a value was missing.
    fn computed(&self, ticked: Vec<Ticked>) -> Vec<Computed> {
        let computed = ticked.into_iter().map(|of| {
            let lacks = of
                .lacks
                .iter()
                .filter_map(|&sink| self.takes_messages(sink));
            Computed {
                lacks: lacks.map(str::to_string).collect(),
                island: of.island,
            }
        });
        computed.collect()
    }

    /// The name of the device that takes the messages of this one of [`Outside::sinks`](crate::port::Outside); none
    /// where it takes something else.
    fn takes_messages(&self, sink: usize) -> Option<&str> {
        let outside = &self.scoped.outside;
        match outside.sinks[sink].shows {
            Shows::Messages(device) => Some(&outside.sources.devices[device].name),
            _ => None,
        }
    }

    /// The devices, each with its number, of two with one name the first.
    fn devices(&self) -> impl Iterator<Item = (usize, &Declaration)> {
        let sources = &self.scoped.outside.sources;
        let is_first =
            |of: &Declaration| sources.device(&of.name).is_some_and(|d| d.node == of.node);
        let devices = sources.devices.iter().enumerate();
        devices.filter(move |(_, of)| is_first(of))
    }
}

impl Session {
    /// Where the channels of each device with lamps stand at this time, by its name.
    fn lights<'n>(&mut self, version: &'n Version<'_>, now: i128) -> Vec<(&'n str, Levels)> {
        let outside = &version.scoped.outside;
        let with_lamps = version
            .devices()
            .filter(|(_, of)| of.kind.ports == Ports::Lamps);
        let levels = with_lamps.map(|(number, of)| {
            let levels = self.lights.levels(now, &version.tree, outside, number);
            (of.name.as_str(), levels)
        });
        levels.collect()
    }

    /// Computes every tick that begins before the end, and gives those of `main` and what they all send to
    /// devices.
    fn computed(
        &mut self,
        version: &Version<'_>,
        end: i128,
        mut by: By<'_>,
    ) -> Result<Given, &'static str> {
        let mut given = Given {
            ticks: Vec::new(),
            out: Some(Out::default()),
        };
        while let Some(now) = self.next_before(end) {
            let computed = self.compute(version, now, &mut given, by.again());
            computed.map_err(|halt| halt.reason)?;
            self.forget(Some(SLOWEST));
        }
        Ok(given)
    }
}
