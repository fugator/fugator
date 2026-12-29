//! `draw` and `draw-strokes` (`77-draw`), and `draw-text` and `text` (`96-lettering`), in a tick. A drawing asks
//! its slots one after the other, each for many values at once: in what order it draws (DRAW-27), then what it draws
//! (`triangles.rs`, `strokes.rs`, `texts.rs`), and in the end, band by band of the target (`target.rs`), what is in
//! the pixels that the shapes cover. The numbers in between come from `crate::draw`.

use std::collections::VecDeque;
use std::rc::Rc;

use super::cells::Key;
use super::collections::ELEMENTS;
use super::lifted::one_of;
use super::raster::AT_ONCE;
use super::strokes::{self, Strokes};
use super::target::{Colors, Painting, Target};
use super::texts::{self, Texts};
use super::triangles::{self, Triangles};
use super::{Task, Walk};
use crate::column::{Column, Data, LOST, Mask, Piece};
use crate::draw::{self, BESIDE, Band, Camera, Drawn, Rays, Room, Shape, V3, View};
use crate::drawing::Drawing;
use crate::kernel::{Blocks, By, Refusal};
use crate::part::FAULT;
use crate::scope::{self, Draws, Says};
use crate::{Lack, Texels};

/// How many steps of the engine that shapes cover with are worth a thread of its own: to start one takes far less.
const WORTH_A_THREAD: usize = 1 << 21;

/// How many bands each thread covers before their values are computed, so that the threads end at about the same time.
const BANDS_OF_A_THREAD: usize = 4;

/// How many bands there are ahead at most: what covers one counts only when its values are computed, and takes some
/// megabytes until then.
const MOST_BANDS: usize = 32;

/// How many steps count for each element that a drawing makes.
const STEPS_OF_AN_ELEMENT: usize = 16;

/// What the drawings at one place give, one lane after the other.
#[derive(Default)]
pub(super) struct Drawings {
    given: Vec<Option<Data>>,
    current: Option<Current>,
}

/// A drawing that is on its way.
struct Current {
    lane: usize,
    target: Target,
    rays: Rays,
    scene: Scene,
    /// How many slots have answered.
    slots: usize,
    /// The slot that computes.
    call: Option<Call>,
    shapes: Vec<Shape>,
    /// The bands that are painted, once there are shapes: the first one now, the others after it.
    bands: VecDeque<Painting>,
    /// On how many threads the shapes cover them.
    threads: usize,
    /// How many of the elements of the tick it holds, and how many of these until all its shapes are drawn.
    elements: usize,
    lasting: usize,
    /// Why it has no value, where a slot has none for an element (FAIL-02).
    why: Option<Lack>,
    /// Whether a slot computes what is in the pixels.
    has_fragments: bool,
    /// Whether a device has drawn all of it.
    is_drawn: bool,
}

enum Scene {
    Mesh(Triangles),
    Strokes(Strokes),
    Texts(Texts),
}

/// A call of a slot for many values, in parts.
struct Call {
    given: Vec<Data>,
    lanes: usize,
    done: usize,
    /// How many of them compute now.
    now: usize,
    parts: Vec<Data>,
}

/// What a slot has given so far.
enum Answer {
    Waits(Call),
    Is(Data),
}

/// The order of these numbers from the least on, equal ones as they come (DRAW-27), and NaN last (FINITE-22).
pub(super) fn ascending(numbers: &Data) -> Vec<usize> {
    let mut order: Vec<usize> = (0..numbers.len()).collect();
    match numbers {
        Data::Int(of) => order.sort_by_key(|&lane| of[lane]),
        Data::Float(of) => order.sort_by(|&a, &b| {
            let by_nan = of[a].is_nan().cmp(&of[b].is_nan());
            of[a].partial_cmp(&of[b]).unwrap_or(by_nan)
        }),
        _ => unreachable!("the checker gives an order numbers"),
    }
    order
}

impl Scene {
    fn slots(&self) -> &'static [Says] {
        match self {
            Scene::Mesh(_) => &triangles::SLOTS,
            Scene::Strokes(_) => &strokes::SLOTS,
            Scene::Texts(_) => &texts::SLOTS,
        }
    }

    /// How many plain values arise before this slot computes and of what it gives, beside that itself.
    fn makes(&self, says: Says) -> usize {
        match self {
            Scene::Mesh(of) => of.makes(says),
            Scene::Strokes(of) => of.makes(says),
            Scene::Texts(of) => of.makes(says),
        }
    }

    /// The value of each hit without `:fragment`.
    fn colors(&self, band: &Band, shapes: &[Shape], rays: &Rays) -> Data {
        match self {
            Scene::Mesh(of) => Triangles::without_a_slot(&of.fragments(band, shapes, rays)),
            Scene::Strokes(_) => Strokes::without_a_slot(band, shapes),
            Scene::Texts(of) => of.colors(&band.hits),
        }
    }

    /// How many plain values `:fragment` gets for each hit.
    fn of_a_hit(&self) -> usize {
        match self {
            Scene::Mesh(of) => of.of_a_hit(),
            Scene::Strokes(of) => of.of_a_hit(),
            Scene::Texts(of) => of.of_a_hit(),
        }
    }
}

impl Scene {
    /// The colours that shapes without a slot give on a target, a raster for each part of them, as the CPU paints it.
    fn painted(
        &self,
        mut target: Target,
        rays: &Rays,
        shapes: &[Shape],
    ) -> Result<Vec<Texels>, &'static str> {
        target.bring()?;
        let mut row = 0;
        while let Some(mut painting) = target.paint_from(row) {
            while painting.band.shapes < shapes.len() {
                let band = vec![&mut painting.band];
                draw::cover(band, (rays, shapes), usize::MAX, 1);
                let values = self.colors(&painting.band, shapes, rays);
                let hits = painting.band.take_hits();
                target.mix(&mut painting, &hits, &values);
            }
            row = painting.band.rows.end;
            target.take(painting);
        }
        Ok(target.painted())
    }
}

impl Current {
    /// What a slot gets.
    fn asks(&self, says: Says) -> Call {
        let (given, lanes) = match (&self.scene, self.bands.front()) {
            (Scene::Mesh(of), Some(painting)) => {
                let given = of.fragments(&painting.band, &self.shapes, &self.rays);
                (given, painting.band.hits.len())
            }
            (Scene::Strokes(of), Some(painting)) => {
                let given = of.fragments(&painting.band, &self.shapes);
                (given, painting.band.hits.len())
            }
            (Scene::Mesh(of), None) => of.asks(says),
            (Scene::Strokes(of), None) => of.asks(says),
            (Scene::Texts(of), _) => of.asks(),
        };
        Call {
            given,
            lanes,
            done: 0,
            now: 0,
            parts: Vec::new(),
        }
    }

    /// What is drawn has no value, as this slot has none in this lane. One element is drawn after the other, and a later
    /// slot has none first where it has none for one before this (FAIL-19): only these go on.
    fn fails(&mut self, says: Says, lane: usize, why: Option<Lack>) {
        self.why = why;
        match &mut self.scene {
            Scene::Mesh(of) => of.ends_before(says),
            Scene::Strokes(of) => of.ends_before(says, lane),
            Scene::Texts(of) => of.ends_before(says, lane),
        }
    }

    /// Adds the bands behind the first one that several threads cover with it.
    fn look_ahead(&mut self) {
        let many = if self.threads > 1 {
            (BANDS_OF_A_THREAD * self.threads).min(MOST_BANDS)
        } else {
            1
        };
        while self.bands.len() < many {
            let last = self.bands.back().expect("there is the first");
            let Some(next) = self.target.paint_from(last.band.rows.end) else {
                break;
            };
            self.bands.push_back(next);
        }
    }

    /// Mixes the values of the hits; whether the whole target is painted then.
    fn painted(&mut self, values: Option<Data>) -> Result<bool, &'static str> {
        if self.is_drawn {
            return Ok(true);
        }
        let mut painting = self.bands.pop_front().expect("it paints");
        if !painting.band.hits.is_empty() {
            let (band, shapes, rays) = (&painting.band, &self.shapes, &self.rays);
            let values = values.unwrap_or_else(|| self.scene.colors(band, shapes, rays));
            let hits = painting.band.take_hits();
            self.target.mix(&mut painting, &hits, &values);
        }
        if painting.band.shapes < self.shapes.len() {
            self.bands.push_front(painting);
            return Ok(false);
        }
        let next = painting.band.rows.end;
        self.target.take(painting);
        if self.bands.is_empty() {
            self.bands.extend(self.target.paint_from(next));
        }
        Ok(self.bands.is_empty())
    }
}

impl<'t> Walk<'t, '_, '_> {
    /// Goes on with a drawing: once its arguments are computed, it computes what its slots give and draws. Whether
    /// all of these lanes are drawn.
    pub(super) fn begin_draw(
        &mut self,
        at: Key,
        drawing: &'t scope::Drawing,
        active: &[bool],
    ) -> Result<bool, &'static str> {
        let (instance, _) = at;
        // Also where another lane has drawn before.
        let is_there = |&part: &usize| self.has((instance, part), active);
        if !drawing.parts().iter().all(is_there) {
            return Ok(false);
        }
        let mut drawings = match self.drawn.remove(&at) {
            Some(drawings) => drawings,
            None => {
                // The font is loaded, too, where no text is set yet (LETTER-03).
                _ = self.fonts_of(at.1);
                if self.draws_in_no_way(instance, drawing, active) {
                    return Ok(false);
                }
                Drawings::default()
            }
        };
        drawings.given.resize(active.len(), None);
        loop {
            if let Some(mut current) = drawings.current.take() {
                let is_done = self.draw_on(at, drawing, &mut current)?;
                if !is_done {
                    drawings.current = Some(current);
                    self.drawn.insert(at, drawings);
                    return Ok(false);
                }
                self.elements -= current.elements;
                if current.why.is_some() {
                    let mut why = vec![None; active.len()];
                    why[current.lane] = current.why;
                    self.fails_so(why);
                    self.drawn.insert(at, drawings);
                    return Ok(false);
                }
                drawings.given[current.lane] = Some(current.target.done());
            }
            let mut lanes = active.iter().zip(&drawings.given);
            let Some(lane) = lanes.position(|(&a, given)| a && given.is_none()) else {
                self.drawn.insert(at, drawings);
                return Ok(true);
            };
            drawings.current = Some(self.drawing_in(at, drawing, lane)?);
        }
    }

    /// The drawing of this lane before its first slot computes.
    fn drawing_in(
        &mut self,
        at: Key,
        drawing: &scope::Drawing,
        lane: usize,
    ) -> Result<Current, &'static str> {
        let (instance, _) = at;
        let target = self.target(at, drawing, lane)?;
        let view = match drawing.option(Says::Camera) {
            Some(camera) => View::of(&self.camera_in((instance, camera), lane)),
            None => Some(View::CANVAS),
        };
        let of = (instance, drawing.args[0]);
        let mut held = target.probes();
        let mut part = |of: &Data, begin: usize, count: usize| {
            held = held.saturating_add(count.saturating_mul(of.size()));
            of.part(begin..begin + count)
        };
        let scene = match drawing.of {
            Draws::Strokes => {
                self.no_events(of)?;
                let elements = self.elements_in(of);
                let (elements, begin, count) = elements.piece(lane);
                Scene::Strokes(Strokes::new(part(elements, begin, count), count))
            }
            Draws::Texts => match &self.computed(of).data {
                Data::Layout(texts) => Scene::Texts(Texts::of_one(Rc::clone(&texts[lane]), 1.0)),
                _ => {
                    self.no_events(of)?;
                    let elements = self.elements_in(of);
                    let (elements, begin, count) = elements.piece(lane);
                    Scene::Texts(Texts::new(part(elements, begin, count), count))
                }
            },
            Draws::Text => {
                let opacity = drawing.option(Says::Opacity).map(|of| {
                    match &self.computed((instance, of)).data {
                        Data::Float(of) => of[lane],
                        _ => unreachable!("the checker gives it the type Float"),
                    }
                });
                let fonts = self.fonts_of(at.1);
                let text = self.set(instance, &drawing.lettering(), &fonts, lane)?;
                Scene::Texts(Texts::of_one(Rc::new(text), opacity.unwrap_or(1.0)))
            }
            Draws::Mesh => {
                let (vertices, begin, of_each) = self.computed(of).data.vertices().piece(lane);
                let vertices = part(vertices, begin, of_each);
                let (instances, count) = self.instances(drawing, instance, lane, part)?;
                Scene::Mesh(Triangles::new(instances, count, vertices, of_each))
            }
        };
        let elements = self.room_for(held)?;
        let mut current = Current {
            lane,
            // Without a view nothing is drawn, and no slot computes (CAM-09).
            rays: target.rays(view.unwrap_or(View::CANVAS)),
            target,
            scene,
            slots: 0,
            call: None,
            shapes: Vec::new(),
            bands: VecDeque::new(),
            threads: 1,
            elements,
            lasting: 0,
            why: None,
            has_fragments: drawing.option(Says::Fragment).is_some(),
            is_drawn: false,
        };
        if view.is_none() {
            current.target.bring()?;
            current.bands.extend(current.target.paint_from(0));
            current.slots = current.scene.slots().len();
            while !current.painted(None)? {}
        }
        Ok(current)
    }

    /// Draws texts that need no slot onto a target.
    pub(super) fn paints_texts(
        &mut self,
        texts: Texts,
        target: Target,
        rays: Rays,
    ) -> Result<Data, &'static str> {
        let elements = self.room_for(target.probes())?;
        let mut current = Current {
            lane: 0,
            target,
            rays,
            scene: Scene::Texts(texts),
            slots: 0,
            call: None,
            shapes: Vec::new(),
            bands: VecDeque::new(),
            threads: 1,
            elements,
            lasting: 0,
            why: None,
            has_fragments: false,
            is_drawn: false,
        };
        loop {
            self.shapes_cover(&mut current)?;
            if current.painted(None)? {
                break;
            }
        }
        self.elements -= current.elements;
        Ok(current.target.done())
    }

    /// The instances of `draw` in the order of their collection (DRAW-26 to DRAW-29), and how many they are.
    fn instances(
        &self,
        drawing: &scope::Drawing,
        instance: usize,
        lane: usize,
        mut part: impl FnMut(&Data, usize, usize) -> Data,
    ) -> Result<(Data, usize), &'static str> {
        let Some(instances) = drawing.option(Says::Instances) else {
            return Ok((Data::Unit(vec![()]), 1));
        };
        let at = (instance, instances);
        if let Data::Raster(rasters) = &self.computed(at).data {
            let texels = rasters[lane].texels();
            texels.bring()?;
            return Ok((part(texels, 0, texels.len()), texels.len()));
        }
        let lists = self.elements_in(at);
        let (instances, begin, count) = lists.piece(lane);
        Ok((part(instances, begin, count), count))
    }

    fn camera_in(&self, camera: Key, lane: usize) -> Camera {
        let camera = &self.computed(camera).data;
        let number = |of: &Data| match of {
            Data::Float(of) => of[lane],
            _ => unreachable!("the checker gives a camera its numbers"),
        };
        let field = |name| camera.field(name).expect("a camera has it (CAM-03)");
        let place = |name| -> V3 {
            let components = field(name).fields();
            std::array::from_fn(|n| number(&components[n]))
        };
        Camera {
            eye: place("eye"),
            target: place("target"),
            up: place("up"),
            fov: number(field("fov")),
            near: number(field("near")),
            far: number(field("far")),
        }
    }

    /// Goes on with a drawing until a slot must compute, or until it is done, and says so.
    fn draw_on(
        &mut self,
        at: Key,
        drawing: &scope::Drawing,
        current: &mut Current,
    ) -> Result<bool, &'static str> {
        while let Some(&says) = current.scene.slots().get(current.slots) {
            let call = current.call.take();
            match (says, &call) {
                (_, Some(_)) => {}
                (Says::Fragment, None) => self.shapes_cover(current)?,
                (_, None) => self.hold(current, current.scene.makes(says))?,
            }
            let slot = drawing.option(says);
            let given = slot.map(|slot| &self.computed((at.0, slot)).data);
            let answer = match (slot, given) {
                (None, _) | (_, None) => None,
                // A value that holds for each element (LETTER-33).
                (_, Some(value)) if !matches!(value, Data::Function(_)) => {
                    let Scene::Texts(of) = &current.scene else {
                        unreachable!("the checker gives a slot its function")
                    };
                    Some(value.pick(&vec![current.lane; of.count()]))
                }
                (Some(slot), _) => {
                    let call = call.unwrap_or_else(|| current.asks(says));
                    match self.go_on((at, slot), says, current, call)? {
                        Answer::Is(values) => Some(values),
                        Answer::Waits(call) => {
                            current.call = Some(call);
                            return Ok(false);
                        }
                    }
                }
            };
            let is_over = match (&mut current.scene, says) {
                (_, Says::Fragment) => {
                    // What the texels of these hits had is gone with them.
                    self.elements -= current.elements - current.lasting;
                    current.elements = current.lasting;
                    current.painted(answer)?
                }
                (Scene::Mesh(of), _) => {
                    of.answered(says, answer);
                    true
                }
                (Scene::Strokes(of), _) => {
                    of.answered(says, answer)?;
                    true
                }
                (Scene::Texts(of), _) => {
                    of.answered(says, answer);
                    true
                }
            };
            current.slots += usize::from(is_over);
        }
        Ok(true)
    }

    /// Counts what a drawing makes and holds while it goes on, before it makes it.
    fn hold(&mut self, current: &mut Current, elements: usize) -> Result<(), &'static str> {
        current.elements += self.room_for(elements)?;
        Ok(())
    }

    fn room_for(&mut self, elements: usize) -> Result<usize, &'static str> {
        self.more_steps(elements.saturating_mul(STEPS_OF_AN_ELEMENT))?;
        self.more_elements(elements)?;
        Ok(elements)
    }

    /// Lets the next shapes cover the band.
    fn shapes_cover(&mut self, current: &mut Current) -> Result<(), &'static str> {
        if current.bands.is_empty() {
            if let Scene::Texts(of) = &mut current.scene {
                self.look_at_signs(of, &current.rays)?;
            }
            self.hold(current, current.scene.makes(Says::Fragment))?;
            current.lasting = current.elements;
            current.shapes = match &mut current.scene {
                Scene::Mesh(of) => of.shapes(&current.rays),
                Scene::Strokes(of) => of.shapes(&current.rays),
                Scene::Texts(of) => of.shapes(&current.rays),
            };
            current.is_drawn = self.drawn_by_a_device(current)?;
            if current.is_drawn {
                return Ok(());
            }
            current.target.bring()?;
            current.bands.extend(current.target.paint_from(0));
            current.threads = self.threads_for(current);
        }
        let Some(painting) = current.bands.front() else {
            return Ok(());
        };
        if painting.band.covered.is_none() {
            if painting.band.shapes == 0 {
                current.look_ahead();
            }
            let bands = current.bands.iter_mut().map(|painting| &mut painting.band);
            let what = (&current.rays, &current.shapes[..]);
            draw::cover(bands.collect(), what, self.steps_left(), current.threads);
        }
        let painting = &current.bands[0];
        self.more_steps(painting.band.covered.expect("it is covered"))?;
        let hits = painting.band.hits.len();
        self.hold(current, hits.saturating_mul(current.scene.of_a_hit()))
    }

    /// Lets the device draw all shapes at once (ADR-0184); whether it did.
    fn drawn_by_a_device(&mut self, current: &mut Current) -> Result<bool, &'static str> {
        let By::Device(device) = &mut self.turn.by else {
            return Ok(false);
        };
        let (target, shapes, rays) = (&current.target, &current.shapes[..], &current.rays);
        let Some(colors) = target.colors().filter(|_| !current.has_fragments) else {
            return Ok(false);
        };
        let (one, each) = match colors {
            Colors::One(color) => (Some(color), None),
            Colors::Each(rasters) => (None, Some(rasters)),
        };
        let of_the_corners = match &current.scene {
            Scene::Mesh(of) => of.colors_of_the_corners(),
            Scene::Strokes(_) => Vec::new(),
            Scene::Texts(_) => return Ok(false),
        };
        let drawn = Drawn {
            rays,
            shapes,
            corners: &of_the_corners,
            blend: target.blend(),
            before: one,
        };
        let on_the_cpu = || {
            let texels = current.scene.painted(target.again(), rays, shapes);
            texels.map_err(str::to_string)
        };
        let sides = [target.width, target.height].map(|side| side as u32);
        let threads = Blocks::default().threads;
        let drawing = Drawing::new(drawn, (sides, each), threads, &on_the_cpu);
        let parts = match device.draw(&drawing) {
            Ok(parts) => parts,
            Err(Refusal::TooLarge | Refusal::NotFinite(_)) => return Ok(false),
            Err(Refusal::Lost(_)) => return Err(LOST),
        };
        current
            .target
            .is_drawn(parts.into_iter().map(Data::computed).collect());
        Ok(true)
    }

    /// How many threads are worth the shapes of a drawing.
    fn threads_for(&self, current: &Current) -> usize {
        let threads = match &self.turn.by {
            By::Cpu(blocks) => blocks.threads,
            By::Device(_) => Blocks::default().threads,
        };
        let Some(first) = current.bands.front().filter(|_| threads > 1) else {
            return 1;
        };
        let (rays, height) = (&current.rays, current.target.height);
        let work = first.band.work_of_all(height, rays, &current.shapes);
        threads.min(work / WORTH_A_THREAD + 1)
    }

    /// Looks what one sees of the signs of some texts. A drawing of a font with very many corners is coarser, rather than
    /// none.
    fn look_at_signs(&mut self, of: &mut Texts, rays: &Rays) -> Result<(), &'static str> {
        let held = self.room_for(of.sizes_make())?;
        of.is_seen_by(rays);
        self.elements -= held;
        for beside in BESIDE {
            // What the values of its hits take must have room, too.
            let points = self.steps_left() / STEPS_OF_AN_ELEMENT + 1;
            let mut room = Room {
                corners: self.elements_left() / 2 / texts::A_CORNER,
                points,
            };
            let has_room = of.has_lines(beside, &mut room);
            self.more_steps((points - room.points) * STEPS_OF_AN_ELEMENT)?;
            if has_room {
                return Ok(());
            }
        }
        Err(ELEMENTS)
    }

    /// Takes over what a slot has given in the lanes that it computed, and lets it compute the next ones.
    fn go_on(
        &mut self,
        (at, slot): (Key, usize),
        says: Says,
        current: &mut Current,
        mut call: Call,
    ) -> Result<Answer, &'static str> {
        if call.now > 0 {
            let lanes = vec![true; call.now];
            if self.has_applied(at, &lanes) {
                let part = self.applied(at, &lanes).data;
                self.elements -= self.leave(at);
                self.more_steps(part.text())?;
                self.hold(current, part.size().saturating_mul(call.now))?;
                call.parts.push(part);
                call.done += call.now;
            } else {
                // The model does not see that something can fail in a function that a slot on the GPU gets as a value, or
                // that a hole stands there (GPU-18, GPU-20).
                let why = self.lacks_of_the_applied(at, &lanes).into_iter();
                let first = why.enumerate().find(|(_, why)| why.is_some());
                let Some((lane, why)) = first.filter(|_| !says.is_on_the_gpu()) else {
                    return Err(FAULT);
                };
                self.elements -= self.leave(at);
                current.fails(says, call.done + lane, why);
                call = current.asks(says);
            }
        }
        call.now = AT_ONCE.min(call.lanes - call.done);
        if call.now == 0 {
            return Ok(Answer::Is(one_of(call.parts)));
        }
        let Data::Function(functions) = &self.computed((at.0, slot)).data else {
            unreachable!("the checker gives a slot its function")
        };
        let functions = vec![functions[current.lane]; call.now];
        let active = vec![true; call.now];
        let texels = call.done..call.done + call.now;
        let given = call
            .given
            .iter()
            .map(|of| Column::new(of.part(texels.clone()), active.clone()));
        self.apply(at, &functions, given.collect(), &active)?;
        if says.is_on_the_gpu() {
            self.calls_on_the_gpu(at);
        }
        Ok(Answer::Waits(call))
    }

    /// What a drawing needs: what a slot computes now, or its arguments and options.
    pub(super) fn needs_of_draw(
        &self,
        at: Key,
        drawing: &scope::Drawing,
        active: &Mask,
    ) -> Vec<Task> {
        let current = self
            .drawn
            .get(&at)
            .and_then(|drawings| drawings.current.as_ref());
        match current.and_then(|current| current.call.as_ref()) {
            Some(call) => self.needs_of_the_applied(at, &vec![true; call.now]),
            None => Task::each(at.0, drawing.parts(), active),
        }
    }

    pub(super) fn compute_draw(&self, at: Key, active: Mask) -> Column {
        let given = &self.drawn[&at].given;
        // A lane that does not draw takes over a value of no meaning.
        let some = given.iter().flatten().next().expect("a lane draws");
        let pieces = given
            .iter()
            .map(|given| (given.as_ref().unwrap_or(some), 0, 1));
        Column::new(Data::joined(&pieces.collect::<Vec<Piece<'_>>>()), active)
    }
}
