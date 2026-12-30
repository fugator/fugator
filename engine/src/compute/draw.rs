//! `draw` and `draw-strokes` (`77-draw`), and `draw-text` and `text` (`96-lettering`), in a tick. A drawing asks
//! its slots one after the other, each for many values at once: in what order it draws (DRAW-27), then what it draws
//! (`triangles.rs`, `strokes.rs`, `texts.rs`), and in the end, band by band of the target (`target.rs`), what is in
//! the pixels that the shapes cover. The numbers in between come from `crate::draw`.

use std::cell::{Cell, OnceCell};
use std::collections::VecDeque;
use std::sync::Arc;

use super::again::{Beside, Found, Of};
use super::cells::Key;
use super::collections::{ELEMENTS, MOST_STEPS};
use super::corners;
use super::fragment::{Fragment, Hits, Learns, Made};
use super::lifted::one_of;
use super::limits::Aside;
use super::painting::{self, Painting};
use super::raster::{AT_ONCE, InBlocks};
use super::slots::AtOnce;
use super::strokes::{self, Strokes};
use super::target::{Holds, Target};
use super::texts::{self, Texts};
use super::triangles::{self, Triangles};
use super::{Task, Walk};
use crate::column::{Column, Data, LOST, Mask, Piece};
use crate::draw::{
    self, BESIDE, Band, ByRows, Camera, Drawn, Rays, Reach, Room, Shape, V3, Values, View,
};
use crate::drawing::{Compares, Corners, Drawing, Mixes, Steps};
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

/// How many hits the bands have together at most whose values are computed at once, if they are more than one.
const MOST_HITS: usize = 1 << 18;

/// How many plain values the probes of the bands hold together at most that mix at once, if they are more than one.
const MOST_PROBES: usize = 1 << 24;

/// From so many hits in a band on several threads are worth the next bands, also where these are covered quickly.
const HITS_OF_A_BAND: usize = 1 << 11;

/// So many corners at least of the triangles of a mesh a device computes also where neither the mesh nor its instances lie
/// there: for fewer the CPU takes less time than the way there.
const CORNERS_FOR_A_DEVICE: usize = 1 << 12;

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
    /// How many of the first bands get the values of their hits at once, and whether the last ones had many.
    together: usize,
    is_dense: bool,
    /// How many threads there are for them, how many of these are worth the shapes, and which shapes reach which band.
    threads: usize,
    covering: usize,
    by_rows: Option<ByRows>,
    /// How many of the elements of the tick it holds, and how many of these until all its shapes are drawn.
    elements: usize,
    lasting: usize,
    /// Why it has no value, where a slot has none for an element (FAIL-02).
    why: Option<Lack>,
    /// What must be computed before a device can draw it, and whether the CPU does so, as something of that lacks a value.
    outside: Vec<Task>,
    stays_here: bool,
    /// Whether nothing is left to draw: a device has drawn all of it, or it comes out as the last one here.
    is_drawn: bool,
    /// What its picture hangs on, if that is to be kept for the next tick, and the last picture where it comes out as that.
    of: Option<Of>,
    again: Option<Data>,
    /// The last picture where only a part of it comes out as another.
    beside: Option<Box<Beside>>,
    /// What counted before the CPU began to draw it in the place of a device that is not ready yet.
    aside: Option<Aside>,
}

/// What a device says to a drawing.
enum OnADevice {
    IsDrawn,
    /// These expressions outside `:fragment` must be computed before.
    Needs(Vec<Task>),
    /// The CPU draws it.
    Not,
    /// The CPU draws it until the device is ready, and that takes it so many seconds.
    NotYet(f64),
}

enum Scene {
    Mesh(Triangles),
    Strokes(Strokes),
    Texts(Texts),
}

/// A call of a slot for many values: for all at once, or in parts.
struct Call {
    /// None once the walk computes it, in parts.
    at_once: Option<AtOnce>,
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

    /// The value of each hit of these bands without `:fragment`. So many threads share them.
    fn colors(&self, bands: &[&Band], shapes: &[Shape], rays: &Rays, threads: usize) -> Data {
        match self {
            Scene::Mesh(of) => of.without_a_slot(bands, shapes, rays, threads),
            Scene::Strokes(_) => Strokes::without_a_slot(bands, shapes, threads),
            Scene::Texts(of) => of.colors(bands),
        }
    }

    /// Where these hits lie in the shapes.
    fn hits(&self, band: &Band, shapes: &[Shape], rays: &Rays) -> Hits {
        match self {
            Scene::Mesh(of) => of.hits(band, shapes, rays),
            Scene::Strokes(of) => of.hits(band, shapes),
            Scene::Texts(_) => unreachable!("no device draws a text"),
        }
    }

    /// Whether a device has the corners of a mesh, or shall compute them.
    fn lies_there(&self) -> bool {
        matches!(self, Scene::Mesh(of) if of.are_there())
    }

    /// Where a device has these triangles, the same on the CPU with their shapes; none where it is gone.
    fn brought(&self, rays: &Rays, threads: usize) -> Option<(Scene, Vec<Shape>)> {
        let Scene::Mesh(of) = self else {
            return None;
        };
        let mut of = of.clone();
        of.come_here().ok()?;
        let shapes = of.shapes(rays, threads);
        Some((Scene::Mesh(of), shapes))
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
    /// What a target holds after these shapes, a raster for each part of it, as the CPU paints it.
    fn painted(
        &self,
        mut target: Target,
        (rays, shapes): (&Rays, &[Shape]),
        fragment: Option<&Fragment>,
    ) -> Result<Vec<Texels>, &'static str> {
        target.bring()?;
        let mut row = 0;
        while let Some(mut painting) = target.paint_from(row) {
            while !painting.is_done {
                let band = vec![&mut painting.band];
                draw::cover(band, (rays, shapes, None), usize::MAX, 1);
                let values = match fragment {
                    _ if painting.band.hits.is_empty() => None,
                    Some(of) => Some(of.on_the_cpu(&self.hits(&painting.band, shapes, rays))?),
                    None => Some(self.colors(&[&painting.band], shapes, rays, 1)),
                };
                let bands = std::slice::from_mut(&mut painting);
                target.mix(bands, values.as_ref(), (shapes.len(), 1));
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
        let bands = self.bands_together();
        let lanes = bands.iter().map(|band| band.hits.len()).sum();
        let threads = painting::worth(lanes, self.threads);
        let (given, lanes) = match (&self.scene, &bands[..]) {
            (Scene::Mesh(of), []) => of.asks(says),
            (Scene::Strokes(of), []) => of.asks(says),
            (Scene::Mesh(of), bands) => (
                of.fragments(bands, &self.shapes, &self.rays, threads),
                lanes,
            ),
            (Scene::Strokes(of), bands) => (of.fragments(bands, &self.shapes, threads), lanes),
            (Scene::Texts(of), _) => of.asks(),
        };
        Call {
            at_once: None,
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

    /// The strokes, built on so many threads: all, or beside the last picture those that can cover something where it changes.
    fn strokes(&mut self, threads: usize) -> Vec<Shape> {
        let Scene::Strokes(strokes) = &mut self.scene else {
            unreachable!("it draws strokes")
        };
        let (shapes, reach) = match self.beside.take() {
            Some(beside) => {
                let last = (beside.strokes(), &beside.partly);
                let (shapes, changes, reach) = strokes.shapes_beside(last, (&self.rays, threads));
                if changes.is_empty() {
                    let again = beside.picture.as_others();
                    self.again = Some(again.expect("it is a raster (`Target::may_keep_tiles`)"));
                    self.is_drawn = true;
                } else {
                    self.target.keeps_but(&beside.picture, changes);
                }
                (shapes, reach)
            }
            None => {
                let shapes = strokes.shapes(&self.rays, threads);
                let reach = self.of.iter().flat_map(|_| shapes.iter().map(Reach::of));
                let reach = reach.collect();
                (shapes, reach)
            }
        };
        if let Some(of) = &mut self.of {
            of.strokes().reach(reach);
        }
        shapes
    }

    /// Lets all of it be drawn where only a part was to be, with all strokes, built on so many threads. Whether that is new.
    fn draws_all(&mut self, threads: usize) -> bool {
        let Some(of) = self.of.as_mut().filter(|_| self.target.keeps_nothing()) else {
            return false;
        };
        self.shapes = of.strokes().all(&self.rays, threads);
        true
    }

    /// Adds the bands behind the first one that go with it, where several threads are worth it.
    fn look_ahead(&mut self) {
        let threads = if self.is_dense {
            self.threads
        } else {
            self.covering
        };
        let many = if threads > 1 {
            (BANDS_OF_A_THREAD * threads).min(MOST_BANDS)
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

    /// The first bands, which get the values of their hits at once.
    fn bands_together(&self) -> Vec<&Band> {
        let bands = self.bands.iter().take(self.together);
        bands.map(|painting| &painting.band).collect()
    }

    /// Mixes the values of the hits of the first bands; whether the whole target is painted then.
    fn painted(&mut self, values: Option<Data>) -> bool {
        if self.is_drawn {
            return true;
        }
        let bands = self.bands_together();
        let hits = bands.iter().map(|band| band.hits.len()).sum::<usize>();
        let values = values.or_else(|| {
            let threads = painting::worth(hits, self.threads);
            let colors = || (self.scene).colors(&bands, &self.shapes, &self.rays, threads);
            (hits > 0).then(colors)
        });
        let together = std::mem::take(&mut self.together);
        self.is_dense = hits > together * HITS_OF_A_BAND;
        let bands = &mut self.bands.make_contiguous()[..together];
        let how = (self.shapes.len(), self.threads);
        self.target.mix(bands, values.as_ref(), how);
        // They come into the target in their order, also one that is done before another.
        while let Some(painting) = self.bands.pop_front_if(|painting| painting.is_done) {
            let next = painting.band.rows.end;
            self.target.take(painting);
            if self.bands.is_empty() {
                self.bands.extend(self.target.paint_from(next));
            }
        }
        self.bands.is_empty()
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
                self.no_longer_counts(&mut current);
                if current.why.is_some() {
                    let mut why = vec![None; active.len()];
                    why[current.lane] = current.why;
                    self.fails_so(why);
                    self.drawn.insert(at, drawings);
                    return Ok(false);
                }
                let lane = current.lane;
                drawings.given[lane] = Some(self.picture_of(at, current));
            }
            let mut lanes = active.iter().zip(&drawings.given);
            let Some(lane) = lanes.position(|(&a, given)| a && given.is_none()) else {
                self.drawn.insert(at, drawings);
                return Ok(true);
            };
            drawings.current = Some(self.drawing_in(at, drawing, lane)?);
        }
    }

    /// What a drawing gives that is done.
    fn picture_of(&mut self, at: Key, current: Current) -> Data {
        let picture = match current.again {
            Some(picture) => picture,
            None => current.target.done(),
        };
        if let Some(of) = current.of {
            self.cells.pictures.keep((at, current.lane), of, &picture);
        }
        picture
    }

    /// Whether these strokes come out as the last ones at this place. Else they may say what their picture hangs on.
    fn come_again(&mut self, at: Key, current: &mut Current) -> bool {
        let Scene::Strokes(strokes) = &current.scene else {
            return false;
        };
        // In an instance that is gone with the tick the next one finds nothing.
        if !self.lets_stand || !self.frames[&at.0].lets_stand() {
            return false;
        }
        let (at, drawn) = (
            (at, current.lane),
            (strokes, &current.rays, &current.target),
        );
        let by_a_device = self.turn.by.is_a_device();
        let pictures = &mut self.cells.pictures;
        match pictures.find(at, drawn, by_a_device, self.cells.ticks) {
            Found::Again(picture) => {
                current.again = Some(picture);
                current.is_drawn = true;
            }
            Found::Another(of, beside) => (current.of, current.beside) = (Some(of), beside),
            Found::Alone => {}
        }
        current.is_drawn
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
            of.part_of(begin..begin + count).into_owned()
        };
        let scene = match drawing.of {
            Draws::Strokes => {
                self.no_events(of)?;
                let elements = self.elements_in(of);
                let (elements, begin, count) = elements.piece(lane);
                Scene::Strokes(Strokes::new(part(elements, begin, count), count))
            }
            Draws::Texts => match &self.computed(of).data {
                Data::Layout(texts) => Scene::Texts(Texts::of_one(Arc::clone(&texts[lane]), 1.0)),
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
                Scene::Texts(Texts::of_one(Arc::new(text), opacity.unwrap_or(1.0)))
            }
            Draws::Mesh => {
                let (vertices, begin, of_each) = self.computed(of).data.vertices().piece(lane);
                let vertices = part(vertices, begin, of_each);
                let there = self.instances_there(drawing, instance, lane);
                let there = there.filter(|_| of_each >= 3);
                let are_there = there.is_some();
                let (instances, count) = match there {
                    Some(there) => {
                        let count = there.len();
                        (there, count)
                    }
                    None => self.instances(drawing, instance, lane, part)?,
                };
                let of = Triangles::new(instances, count, vertices, of_each);
                Scene::Mesh(match are_there || self.is_for_a_device(drawing, &of) {
                    true => self.there((at, lane), drawing, of)?,
                    false => of,
                })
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
            together: 0,
            is_dense: false,
            threads: 1,
            covering: 1,
            by_rows: None,
            elements,
            lasting: 0,
            why: None,
            outside: Vec::new(),
            stays_here: false,
            is_drawn: false,
            of: None,
            again: None,
            beside: None,
            aside: None,
        };
        if view.is_none() {
            current.target.bring()?;
            current.bands.extend(current.target.paint_from(0));
            current.slots = current.scene.slots().len();
            loop {
                current.together = current.bands.len();
                if current.painted(None) {
                    break;
                }
            }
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
            together: 0,
            is_dense: false,
            threads: 1,
            covering: 1,
            by_rows: None,
            elements,
            lasting: 0,
            why: None,
            outside: Vec::new(),
            stays_here: false,
            is_drawn: false,
            of: None,
            again: None,
            beside: None,
            aside: None,
        };
        loop {
            let covers = self.shapes_cover(&mut current, None)?;
            assert!(covers, "without a slot nothing must be computed before");
            if current.painted(None) {
                break;
            }
        }
        self.no_longer_counts(&mut current);
        Ok(current.target.done())
    }

    /// The instances of `draw` where they are the texels of a raster on a device that may also compute what `:vertex` gives for
    /// them. An `:order` the CPU makes (DRAW-27).
    fn instances_there(
        &self,
        drawing: &scope::Drawing,
        instance: usize,
        lane: usize,
    ) -> Option<Data> {
        if !self.turn.by.is_a_device() || drawing.option(Says::Order).is_some() {
            return None;
        }
        drawing.option(Says::Vertex)?;
        let instances = (instance, drawing.option(Says::Instances)?);
        let Data::Raster(rasters) = &self.computed(instances).data else {
            return None;
        };
        let texels = rasters[lane].texels();
        texels.lies_there().then(|| texels.clone())
    }

    /// Whether a device shall compute the corners of these triangles, as they are so many.
    fn is_for_a_device(&self, drawing: &scope::Drawing, of: &Triangles) -> bool {
        self.turn.by.is_a_device()
            && of.vertices() >= CORNERS_FOR_A_DEVICE
            && of.sides()[0] >= 3
            && drawing.option(Says::Order).is_none()
            && (drawing.option(Says::Vertex).is_some() || of.sides()[1] == 1)
    }

    /// These triangles for a device that computes their corners, or has them.
    fn there(
        &mut self,
        at: (Key, usize),
        drawing: &scope::Drawing,
        of: Triangles,
    ) -> Result<Triangles, &'static str> {
        let [vertices, _] = of.given();
        let vertices = match vertices.len() >= CORNERS_FOR_A_DEVICE {
            true => self.mesh_there(at, vertices)?,
            false => None,
        };
        // Without a slot only a mesh that stands is worth it.
        Ok(
            match vertices.is_none() && drawing.option(Says::Vertex).is_none() {
                true => of,
                false => of.there(vertices),
            },
        )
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
                (Says::Fragment, None) => {
                    let slot = drawing.option(says).map(|slot| (at.0, slot));
                    let begins = current.bands.is_empty() && slot.is_none();
                    if !(begins && self.come_again(at, current))
                        && !self.shapes_cover(current, slot)?
                    {
                        return Ok(false);
                    }
                }
                (Says::Vertex, None) if current.scene.lies_there() => {
                    match drawing.option(says) {
                        Some(slot) if !self.vertices_there((at, slot), current)? => {
                            return Ok(false);
                        }
                        _ => {}
                    }
                    if current.scene.lies_there() {
                        current.slots += 1;
                        continue;
                    }
                    self.hold(current, current.scene.makes(says))?;
                }
                (_, None) => self.hold(current, current.scene.makes(says))?,
            }
            let slot = drawing.option(says);
            let given = slot.map(|slot| &self.computed((at.0, slot)).data);
            let answer = match (slot, given) {
                (None, _) | (_, None) => None,
                _ if current.is_drawn => None,
                // A value that holds for each element (LETTER-33).
                (_, Some(value)) if !matches!(value, Data::Function(_)) => {
                    let Scene::Texts(of) = &current.scene else {
                        unreachable!("the checker gives a slot its function")
                    };
                    Some(value.pick(&vec![current.lane; of.count()]))
                }
                (Some(slot), _) => {
                    let call = call.unwrap_or_else(|| {
                        let call = current.asks(says);
                        let at_once = self.begin_at_once(slot, call.lanes);
                        Call { at_once, ..call }
                    });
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
                    self.fewer_elements(current.elements - current.lasting);
                    current.elements = current.lasting;
                    current.painted(answer)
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

    /// Lets the device compute this slot for the corners of all triangles, or brings what lies there. Or not yet, where something
    /// outside the slot must be computed before.
    fn vertices_there(
        &mut self,
        (at, slot): (Key, usize),
        current: &mut Current,
    ) -> Result<bool, &'static str> {
        current.outside.clear();
        let Data::Function(functions) = &self.computed((at.0, slot)).data else {
            unreachable!("the checker gives a slot its function")
        };
        let function = functions[current.lane];
        let Scene::Mesh(of) = &mut current.scene else {
            unreachable!("only a mesh has vertices")
        };
        let [vertices, instances] = of.given();
        match self.corners(function, vertices, instances)? {
            corners::Corners::There(vertices) => of.answered(Says::Vertex, Some(vertices)),
            corners::Corners::Needs(tasks) => {
                current.outside = tasks;
                return Ok(false);
            }
            corners::Corners::Here => {
                self.cells.meshes.is_not_for_a_device((at, current.lane));
                self.comes_here(current)?;
            }
        }
        Ok(true)
    }

    /// Brings what lies on the device of a mesh.
    fn comes_here(&mut self, current: &mut Current) -> Result<(), &'static str> {
        let Scene::Mesh(of) = &mut current.scene else {
            unreachable!("nothing else lies there")
        };
        let [values, _] = of.values_there();
        of.come_here()?;
        self.hold(current, values)
    }

    /// Nothing of a drawing that is done counts any more but what it gives.
    fn no_longer_counts(&mut self, current: &mut Current) {
        if let Some(aside) = current.aside.take() {
            self.counts_again(aside);
            current.elements = current.lasting;
        }
        self.fewer_elements(current.elements);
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

    /// Lets the next shapes cover the band; or not yet, where something outside this slot must be computed before.
    fn shapes_cover(
        &mut self,
        current: &mut Current,
        slot: Option<Key>,
    ) -> Result<bool, &'static str> {
        if current.bands.is_empty() {
            // Else a device has waited with them.
            if std::mem::take(&mut current.outside).is_empty() && !current.stays_here {
                if let Scene::Texts(of) = &mut current.scene {
                    self.look_at_signs(of, &current.rays)?;
                }
                self.hold(current, current.scene.makes(Says::Fragment))?;
                current.lasting = current.elements;
                let threads = self.threads();
                current.shapes = match &mut current.scene {
                    Scene::Mesh(of) => of.shapes(&current.rays, threads),
                    Scene::Strokes(_) => current.strokes(threads),
                    Scene::Texts(of) => of.shapes(&current.rays),
                };
                if current.is_drawn {
                    return Ok(true);
                }
            }
            let mut drawn = self.drawn_by_a_device(current, slot)?;
            // What the CPU makes only until the device is ready counts toward no limit.
            let mut aside = None;
            let is_refused = matches!(drawn, OnADevice::Not | OnADevice::NotYet(_));
            if is_refused && current.scene.lies_there() {
                let counted = current.elements;
                if matches!(drawn, OnADevice::NotYet(_)) {
                    aside = Some(self.counts_not());
                }
                self.comes_here(current)?;
                self.hold(current, current.scene.makes(Says::Fragment))?;
                let threads = self.threads();
                let Scene::Mesh(of) = &current.scene else {
                    unreachable!("nothing else lies there")
                };
                current.shapes = of.shapes(&current.rays, threads);
                drawn = self.drawn_by_a_device(current, slot)?;
                let is_for_now = matches!(drawn, OnADevice::NotYet(_));
                if let Some(aside) = aside.take_if(|_| !is_for_now) {
                    let made = current.elements - counted;
                    self.counts_again(aside);
                    current.elements = counted;
                    // The device may have the shader for these shapes before those for the corners.
                    if matches!(drawn, OnADevice::Not) {
                        self.hold(current, made)?;
                    }
                }
                if aside.is_none() {
                    current.lasting = current.elements;
                }
            }
            // It may have no room for the last picture beside this one. And the CPU never draws a part of what is the device's.
            let is_refused = matches!(drawn, OnADevice::Not | OnADevice::NotYet(_));
            if is_refused && self.turn.by.is_a_device() && current.draws_all(self.threads()) {
                drawn = self.drawn_by_a_device(current, slot)?;
            }
            match drawn {
                OnADevice::IsDrawn => {
                    current.is_drawn = true;
                    return Ok(true);
                }
                OnADevice::Needs(tasks) => {
                    current.outside = tasks;
                    return Ok(false);
                }
                OnADevice::NotYet(takes) => {
                    self.in_its_place -= takes;
                    current.aside = Some(aside.unwrap_or_else(|| self.counts_not()));
                    current.of = None;
                }
                OnADevice::Not => current.of.iter_mut().for_each(Of::is_by_the_cpu),
            }
            current.target.bring()?;
            current.bands.extend(current.target.paint_from(0));
            current.threads = self.threads();
            current.covering = self.threads_for(current);
            current.by_rows = ByRows::of(&current.shapes, &current.rays, self.threads());
        }
        let Some(painting) = current.bands.front() else {
            return Ok(true);
        };
        if painting.band.covered.is_none() {
            if painting.band.shapes == 0 {
                current.look_ahead();
            }
            let bands = current
                .bands
                .iter_mut()
                .filter(|painting| !painting.is_done);
            let bands = bands.map(|painting| &mut painting.band);
            let by_rows = current.by_rows.as_ref();
            let what = (&current.rays, &current.shapes[..], by_rows);
            draw::cover(bands.collect(), what, self.steps_left(), current.covering);
        }
        let of_a_hit = current.scene.of_a_hit();
        let with_its_value = of_a_hit + current.target.of_a_value();
        let with_probes = (MOST_PROBES / current.target.probes()).max(1);
        let mut hits = 0;
        for painting in current.bands.iter().take(with_probes) {
            let steps = match painting.band.covered {
                Some(steps) => steps,
                None if painting.is_done => 0,
                None => break,
            };
            let with_these = hits + painting.band.hits.len();
            let is_little = with_these <= MOST_HITS
                && with_these.saturating_mul(with_its_value) <= self.elements_left() / 4;
            if current.together > 0 && !is_little {
                break;
            }
            self.more_steps(steps)?;
            hits = with_these;
            current.together += 1;
        }
        self.hold(current, hits.saturating_mul(of_a_hit))?;
        Ok(true)
    }

    /// Lets the device draw all shapes at once (ADR-0184), with the kernel of this slot where there is one.
    fn drawn_by_a_device(
        &mut self,
        current: &mut Current,
        slot: Option<Key>,
    ) -> Result<OnADevice, &'static str> {
        let (target, shapes, rays) = (&current.target, &current.shapes[..], &current.rays);
        if !self.turn.by.is_a_device() || current.stays_here {
            return Ok(OnADevice::Not);
        }
        let are_there = current.scene.lies_there();
        let is_empty = shapes.is_empty() && !are_there;
        let fragment = match slot {
            // No texel asks for it.
            Some(_) if is_empty => None,
            Some(slot) => match self.fragment_of(slot, current) {
                Ok(Made::Fragment(fragment)) => Some(fragment),
                Ok(Made::Needs(tasks)) => return Ok(OnADevice::Needs(tasks)),
                Err(_) => return Ok(OnADevice::Not),
            },
            None => None,
        };
        let rasters = fragment.as_ref().map(|of| of.rasters()).unwrap_or_default();
        let kernel = fragment.as_ref().map(|of| of.for_a_device(&rasters));
        let content = target.content();
        let before: Vec<_> = content.before.iter().map(Holds::one).collect();
        let last = content
            .last
            .iter()
            .flat_map(|(parts, _)| parts.iter().copied());
        let rasters_before = content.before.iter().filter_map(Holds::each).chain(last);
        let is_a_color = matches!(content.fields[..], [Mixes::AsAColor]);
        let of_the_corners = match &current.scene {
            Scene::Mesh(of) if fragment.is_none() && !shapes.is_empty() => {
                of.colors_of_the_corners()
            }
            _ => Vec::new(),
        };
        let corners = match &current.scene {
            Scene::Mesh(of) if are_there => {
                let room = self.elements_left();
                let takes = of.values_there().into_iter().fold(0, usize::saturating_add);
                Some(Corners {
                    can_come: takes <= room / 2,
                    ..of.corners(fragment.is_some(), rays)
                })
            }
            _ => None,
        };
        let values = match (&current.scene, &fragment) {
            _ if is_empty => Values::OfTheCorners(&[]),
            (_, None) if !is_a_color => return Ok(OnADevice::Not),
            (Scene::Mesh(_), None) => Values::OfTheCorners(&of_the_corners),
            (Scene::Mesh(of), Some(_)) => Values::FromVertices(of.for_a_device().1),
            (Scene::Strokes(_), None) => Values::OfTheStrokes,
            (Scene::Strokes(of), Some(fragment)) => Values::FromPoints {
                elements: of.for_a_device().0,
                reads_the_color: fragment.reads_the_color(),
                reads_the_place: fragment.reads_the_place(),
            },
            (Scene::Texts(of), _) => Values::OfTheTexts(of.colors_of_all()),
        };
        let drawn = Drawn {
            rays,
            shapes,
            values,
            blend: target.blend(),
            before: &before,
            has_depths: content.has_depths,
            asks_the_middle: (content.fields.iter()).any(|field| matches!(field, Mixes::Never(..))),
            changes: content.last.as_ref().map(|&(_, changes)| changes),
            has_colors: matches!(&current.scene, Scene::Strokes(of) if of.has_colors()),
            there: corners.as_ref().map_or(0, Corners::triangles),
        };
        let steps = Steps {
            of_a_hit: fragment.as_ref().map_or(0, |of| of.made()),
            numbers: current.scene.of_a_hit(),
            most: self.steps_left_on_the_device(),
            made: Cell::new(0),
            most_for_the_sheet: MOST_STEPS.saturating_sub(self.for_the_sheets),
            for_the_sheet: Cell::new(0),
            left: self.in_its_place,
            takes: Cell::new(0.0),
        };
        let sides = [target.width, target.height].map(|side| side as u32);
        let threads = self.threads();
        // Who compares needs the shapes also where the device has their corners.
        let brought = OnceCell::new();
        let here = || match are_there {
            true => brought
                .get_or_init(|| current.scene.brought(rays, threads))
                .as_ref()
                .map(|(scene, shapes)| (scene, &shapes[..])),
            false => Some((&current.scene, shapes)),
        };
        let on_the_cpu = || {
            let (scene, shapes) = here().ok_or(LOST)?;
            let fragment = fragment.as_deref();
            let texels = scene.painted(target.again(), (rays, shapes), fragment);
            texels.map_err(str::to_string)
        };
        let is_near_an_edge = |texel| {
            here().is_some_and(|(_, shapes)| Drawn { shapes, ..drawn }.is_near_an_edge(texel))
        };
        let drawing = Drawing::new(
            (drawn, kernel, corners),
            (sides, content.fields.clone(), rasters_before.collect()),
            threads,
            &steps,
            Compares {
                on_the_cpu: &on_the_cpu,
                is_near_an_edge: &is_near_an_edge,
            },
        );
        let number = self.costs_a_pass(None);
        let By::Device(device) = &mut self.turn.by else {
            unreachable!("a device draws it")
        };
        device.times(number);
        let drawn = device.draw(&drawing);
        if let Some(costs) = self.turn.costs {
            costs.goes_on_beside(&mut self.turn.by);
        }
        self.for_the_sheets += steps.for_the_sheet.get();
        let parts = match drawn {
            Ok(parts) => parts,
            Err(Refusal::TooLarge | Refusal::NotFinite) => return Ok(OnADevice::Not),
            Err(Refusal::NotYet) => return Ok(OnADevice::NotYet(steps.takes.get())),
            Err(Refusal::Lost(_)) => return Err(LOST),
        };
        self.on_the_device = self.on_the_device.saturating_add(steps.made.get());
        let parts = parts.into_iter().map(Data::computed).collect();
        current.target.is_drawn(parts);
        Ok(OnADevice::IsDrawn)
    }

    /// The kernel of this slot for the shapes of a drawing.
    fn fragment_of(&self, slot: Key, current: &Current) -> Result<Made, &'static str> {
        let Data::Function(functions) = &self.computed(slot).data else {
            unreachable!("the checker gives a slot its function")
        };
        let of = match &current.scene {
            Scene::Mesh(of) => {
                let (vertices, _, instances) = of.for_a_device();
                (vertices, instances)
            }
            Scene::Strokes(of) => (Learns::APoint, of.for_a_device().1),
            Scene::Texts(_) => unreachable!("a text has no such slot"),
        };
        self.fragment(functions[current.lane], of, &current.target.drawn())
    }

    /// How many threads it may take.
    fn threads(&self) -> usize {
        match &self.turn.by {
            By::Cpu(blocks) => blocks.threads,
            By::Device(_) => Blocks::default().threads,
        }
    }

    /// How many threads are worth the shapes of a drawing.
    fn threads_for(&self, current: &Current) -> usize {
        let threads = self.threads();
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
        self.fewer_elements(held);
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
        let Data::Function(functions) = &self.computed((at.0, slot)).data else {
            unreachable!("the checker gives a slot its function")
        };
        let function = functions[current.lane];
        let is_a_vertex = matches!((&current.scene, says), (Scene::Mesh(_), Says::Vertex));
        if let Some(mut at_once) = call.at_once.take() {
            let in_a_row = || call.given.iter().map(|of| (of, 0)).collect();
            let given: (Vec<_>, _) = match &current.scene {
                Scene::Mesh(of) if is_a_vertex => {
                    let [vertices, instances] = of.given();
                    (vec![(vertices, 0), (instances, 1)], of.sides())
                }
                _ => (in_a_row(), [call.lanes, 1]),
            };
            let (is_on_the_gpu, given) = (says.is_on_the_gpu(), (&given.0[..], given.1));
            let slot = (slot, function);
            match self.slot_at_once(slot, given, is_on_the_gpu, &mut at_once)? {
                InBlocks::Computed(values) => {
                    self.hold(current, values.size().saturating_mul(call.lanes))?;
                    return Ok(Answer::Is(values));
                }
                InBlocks::Needs(tasks) => {
                    at_once.outside = tasks;
                    call.at_once = Some(at_once);
                    return Ok(Answer::Waits(call));
                }
                InBlocks::Never => {}
            }
        }
        if let Scene::Mesh(of) = &current.scene
            && is_a_vertex
            && call.given.is_empty()
        {
            call.given = of.one_by_one();
        }
        if call.now > 0 {
            let lanes = vec![true; call.now];
            if self.has_applied(at, &lanes) {
                let part = self.applied(at, &lanes).data;
                let held = self.leave(at);
                self.fewer_elements(held);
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
                let held = self.leave(at);
                self.fewer_elements(held);
                current.fails(says, call.done + lane, why);
                call = current.asks(says);
            }
        }
        call.now = AT_ONCE.min(call.lanes - call.done);
        if call.now == 0 {
            return Ok(Answer::Is(one_of(call.parts)));
        }
        let functions = vec![function; call.now];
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
        match current {
            Some(Current {
                call: Some(Call {
                    at_once: Some(of), ..
                }),
                ..
            }) => of.outside.clone(),
            Some(Current {
                call: Some(call), ..
            }) => self.needs_of_the_applied(at, &vec![true; call.now]),
            Some(current) if !current.outside.is_empty() => current.outside.clone(),
            _ => Task::each(at.0, drawing.parts(), active),
        }
    }

    /// Goes on with a drawing for which all is done that the blocks or a device want before they compute a slot, but something
    /// of that lacks a value: now the walk computes the slot, or the CPU, as not each lane may need it (IF-02). Whether it did.
    pub(super) fn draws_another_way(&mut self, at: Key) -> Result<bool, &'static str> {
        let current = self.drawn.get(&at).and_then(|of| of.current.as_ref());
        let outside = current.and_then(|current| match &current.call {
            Some(call) => call.at_once.as_ref().map(|of| &of.outside),
            None => Some(&current.outside).filter(|outside| !outside.is_empty()),
        });
        if outside.is_none_or(|outside| self.are_all_there(outside)) {
            return Ok(false);
        }
        let mut drawings = self.drawn.remove(&at).expect("it draws");
        let current = drawings.current.as_mut().expect("it draws");
        current.outside.clear();
        match &mut current.call {
            Some(call) => call.at_once = None,
            None if current.scene.slots()[current.slots] == Says::Fragment => {
                current.stays_here = true;
            }
            None => self.comes_here(current)?,
        }
        self.drawn.insert(at, drawings);
        Ok(true)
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
