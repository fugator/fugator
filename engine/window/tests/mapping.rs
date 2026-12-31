//! The mapping without a window: a mouse and keys go in, and the surfaces lie where one has put them, in the window, in the
//! file and on the wall.

use std::path::{Path, PathBuf};

use egui::epaint::{Mesh, Vertex};
use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2};
use fugator::mapping::{Beam, Mapping, Point, Side, Surface, beside};
use fugator::medium::Fit;
use fugator::picture::Format;
use fugator_window::mapping::{
    BESIDE, FLAT, FRONT, GONE, GRID, MIRRORS, Mapper, NEW, REPLACES, SOFT, SOFTENS, TURNS, UNDO,
    Wall,
};
use fugator_window::paint::PICTURE;
use fugator_window::thrown::Thrown;

const SIZE: Vec2 = Vec2::new(1200.0, 500.0);
/// The picture of the program, in texels.
const PICTURE_SIZE: [u32; 2] = [160, 90];

struct Table {
    context: egui::Context,
    mapper: Mapper,
    /// The projectors beside it, and what one has chosen to see last.
    wall: Wall,
    chosen: Option<Beam>,
    is_seen: bool,
    /// In seconds; each frame takes a sixtieth.
    time: f64,
    texts: Vec<(String, Rect)>,
    /// What is drawn of the picture: on the left the one of the program, and on the right what the wall shows of it.
    meshes: Vec<Mesh>,
}

fn file(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    beside(&folder.join("show.fuga"))
}

impl Table {
    fn new(file: &Path) -> Table {
        let context = egui::Context::default();
        context.set_fonts(fugator_window::of_this_computer().unwrap());
        let mut mapper = Mapper::default();
        mapper.keeps_in(file.to_path_buf());
        mapper.begins();
        mapper.is_of(Some("wand".to_string()));
        let mut table = Table {
            context,
            mapper,
            wall: Wall::default(),
            chosen: None,
            is_seen: true,
            time: 0.0,
            texts: Vec::new(),
            meshes: Vec::new(),
        };
        table.settles();
        table
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            time: Some(self.time),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            events,
            ..RawInput::default()
        };
        let output = self.context.run_ui(input, |ui| {
            if self.is_seen {
                let chosen = self.mapper.show(Some(PICTURE_SIZE), &self.wall, ui);
                self.chosen = chosen.or(self.chosen.take());
            }
            self.mapper.keep(ui);
        });
        self.texts.clear();
        self.meshes.clear();
        for of in &output.shapes {
            collects(&of.shape, &mut self.texts, &mut self.meshes);
        }
        output.drop_without_applying_deltas();
    }

    fn settles(&mut self) {
        (0..4).for_each(|_| self.frame(Vec::new()));
    }

    fn presses(&mut self, text: &str) {
        let place = self.texts.iter().find(|(of, _)| of == text);
        let at = place.unwrap_or_else(|| panic!("no {text} in {:?}", self.texts));
        let at = at.1.center();
        self.drags(at, at);
        self.settles();
    }

    fn has(&self, text: &str) -> bool {
        self.texts.iter().any(|(of, _)| of.contains(text))
    }

    fn drags(&mut self, from: Pos2, to: Pos2) {
        self.takes(from, to);
        self.lets_go(to);
    }

    fn takes(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.frame(vec![button(from, true)]);
        self.frame(vec![Event::PointerMoved(to)]);
    }

    fn lets_go(&mut self, at: Pos2) {
        self.frame(vec![button(at, false)]);
        self.frame(Vec::new());
    }

    fn types(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    /// The picture of the program on the left, as it lies there.
    fn picture(&self) -> Rect {
        self.meshes[0].calc_bounds()
    }

    /// Where a place of one side lies in the window. As long as no surface reaches far beyond the picture both sides have
    /// the same scale, and each stands in the middle of its half.
    fn at(&self, side: Side, [x, y]: Point) -> Pos2 {
        let picture = self.picture();
        let other = SIZE.x - 2.0 * picture.center().x;
        let beside = if side == Side::Wall { other } else { 0.0 };
        picture.min + Vec2::new(x as f32, y as f32) * picture.size() + Vec2::new(beside, 0.0)
    }

    fn surfaces(&self) -> &[Surface] {
        self.mapper.mapping().surfaces("wand")
    }

    fn corners(&self, k: usize, side: Side) -> [Point; 4] {
        self.surfaces()[k].corners(side)
    }
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn collects(shape: &Shape, texts: &mut Vec<(String, Rect)>, meshes: &mut Vec<Mesh>) {
    match shape {
        Shape::Text(text) => {
            let place = text.galley.rect.translate(text.pos.to_vec2());
            texts.push((text.galley.text().to_string(), place));
        }
        Shape::Mesh(mesh) if mesh.texture_id == PICTURE => meshes.push(Mesh::clone(mesh)),
        Shape::Vec(shapes) => shapes.iter().for_each(|of| collects(of, texts, meshes)),
        _ => {}
    }
}

fn is_near(a: Point, b: Point) -> bool {
    // A pixel of the window is some thousandths of the picture.
    (a[0] - b[0]).abs() < 0.004 && (a[1] - b[1]).abs() < 0.004
}

/// Without a surface, and with the first one, the wall shows the picture as it is.
#[test]
fn the_first_surface_leaves_the_wall_as_it_was() {
    let mut table = Table::new(&file("first"));
    let whole = table.meshes[1].calc_bounds();
    assert!((whole.size() - table.picture().size()).length() < 0.01);
    assert!((whole.min - table.at(Side::Wall, [0.0, 0.0])).length() < 1.0);
    table.presses(NEW);
    assert_eq!(table.surfaces(), [Surface::whole("1".to_string())]);
    let mesh = &table.meshes[1];
    let lit: Vec<_> = mesh
        .vertices
        .iter()
        .filter(|of| of.color == Color32::WHITE)
        .collect();
    assert_eq!(lit.len(), 4);
    for of in lit {
        let lies = whole.min + of.uv.to_vec2() * whole.size();
        assert!((lies - of.pos).length() < 0.01);
    }
}

/// A corner goes where the mouse takes it, on the wall and in the picture each by itself, and Escape takes it back.
#[test]
fn a_corner_goes_with_the_mouse() {
    let mut table = Table::new(&file("corner"));
    table.presses(NEW);
    let [from, to] = [[0.0, 0.0], [0.25, 0.3]].map(|at| table.at(Side::Wall, at));
    // One need not hit its middle.
    let off = Vec2::new(3.0, -2.0);
    table.drags(from + off, to + off);
    assert!(is_near(table.corners(0, Side::Wall)[0], [0.25, 0.3]));
    assert_eq!(table.corners(0, Side::Picture)[0], [0.0, 0.0]);
    let [from, to] = [[1.0, 1.0], [0.5, 0.9]].map(|at| table.at(Side::Picture, at));
    table.drags(from, to);
    assert!(is_near(table.corners(0, Side::Picture)[2], [0.5, 0.9]));
    assert_eq!(table.corners(0, Side::Wall)[2], [1.0, 1.0]);
    let before = table.surfaces().to_vec();
    let [from, to] = [[1.0, 0.0], [0.7, 0.2]].map(|at| table.at(Side::Wall, at));
    table.takes(from, to);
    assert_ne!(table.surfaces(), before);
    table.types(Key::Escape, Modifiers::NONE);
    assert_eq!(table.surfaces(), before);
    table.lets_go(to);
    assert_eq!(table.surfaces(), before);
}

/// Nothing below the buttons moves when one chooses something, else it would slip away under the mouse.
#[test]
fn choosing_moves_nothing_in_the_window() {
    let mut table = Table::new(&file("still"));
    table.presses(NEW);
    let chosen = table.picture();
    let beside = table.at(Side::Picture, [-0.05, -0.05]);
    table.drags(beside, beside);
    table.settles();
    assert!(!table.has(GONE));
    assert_eq!(table.picture(), chosen);
}

/// A click chooses and moves nothing. A surface that one takes in its middle goes as a whole, and the chosen one goes
/// before one that lies over it.
#[test]
fn a_surface_goes_as_a_whole() {
    let mut table = Table::new(&file("whole"));
    table.presses(NEW);
    table.presses(NEW);
    let middle = table.at(Side::Wall, [0.5, 0.5]);
    let before = table.surfaces().to_vec();
    table.drags(middle, middle);
    assert_eq!(table.surfaces(), before);
    let to = table.at(Side::Wall, [0.6, 0.4]);
    table.drags(middle, to);
    assert!(is_near(table.corners(1, Side::Wall)[0], [0.4, 0.2]));
    assert_eq!(table.surfaces()[0], before[0]);
    // The first one, by its name.
    table.presses("1");
    let [from, to] = [[0.55, 0.45], [0.55, 0.5]].map(|at| table.at(Side::Wall, at));
    table.drags(from, to);
    assert!(is_near(table.corners(0, Side::Wall)[0], [0.0, 0.05]));
}

/// A corner that comes near one of another surface goes there, so that they meet, unless one holds Alt.
#[test]
fn corners_meet() {
    let mut table = Table::new(&file("meet"));
    table.presses(NEW);
    table.presses(NEW);
    for side in [Side::Picture, Side::Wall] {
        let [from, to] = [[0.3, 0.3], [0.0, 0.0]].map(|at| table.at(side, at));
        let near = to + Vec2::new(4.0, 3.0);
        table.frame(vec![Event::ModifiersChanged(Modifiers::ALT)]);
        table.drags(from, near);
        assert_ne!(table.corners(1, side)[0], [0.0, 0.0]);
        table.presses(UNDO);
        table.presses("2");
        table.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
        table.drags(from, near);
        assert_eq!(table.corners(1, side)[0], [0.0, 0.0]);
        // It is that of the chosen one that goes.
        table.takes(to, near + Vec2::new(100.0, 60.0));
        table.lets_go(near + Vec2::new(100.0, 60.0));
        assert_ne!(table.corners(1, side)[0], [0.0, 0.0]);
        assert_eq!(table.corners(0, side)[0], [0.0, 0.0]);
    }
}

/// The arrows move a point by one texel of the picture, with Shift by ten, and one goes back over all that at once.
#[test]
fn the_arrows_move_by_a_texel() {
    let mut table = Table::new(&file("arrows"));
    table.presses(NEW);
    let corner = table.at(Side::Wall, [0.0, 0.0]);
    table.drags(corner, corner);
    for _ in 0..3 {
        table.types(Key::ArrowRight, Modifiers::NONE);
    }
    table.types(Key::ArrowDown, Modifiers::SHIFT);
    table.types(Key::ArrowUp, Modifiers::NONE);
    let [x, y] = table.corners(0, Side::Wall)[0];
    assert!(
        (x - 3.0 / 160.0).abs() < 1e-5 && (y - 9.0 / 90.0).abs() < 1e-5,
        "{x} {y}"
    );
    table.presses(UNDO);
    assert_eq!(table.surfaces(), [Surface::whole("1".to_string())]);
    table.presses(UNDO);
    assert_eq!(table.surfaces(), []);
}

/// Each step can be taken back, and the surface that one sees is that of the text on its button.
#[test]
fn each_button_is_a_step() {
    let path = file("buttons");
    let mut made = Mapping::default();
    let mut bent = Surface::whole("a".to_string());
    bent.is_divided([2, 2]);
    bent.puts(Side::Wall, 4, [0.6, 0.55]);
    made.change("wand", |of| {
        of.extend([bent, Surface::middle("b".to_string())])
    });
    made.keep(&path).unwrap();
    let mut table = Table::new(&path);
    assert_eq!(table.mapper.mapping(), &made);
    for button in [FLAT, TURNS, MIRRORS, FRONT, GONE] {
        table.presses("a");
        table.presses(button);
        assert_ne!(table.mapper.mapping(), &made, "{button}");
        table.presses(UNDO);
        assert_eq!(table.mapper.mapping(), &made, "{button}");
    }
    table.presses("a");
    table.presses(FRONT);
    assert_eq!(table.surfaces()[1].name, "a");
    // One goes on with it, and it is in front already.
    assert!(!table.has(FRONT));
}

/// What one lets go of stands in the file, and not before; the next window begins with it, and one without a surface has
/// no file. The mapping of another output stays.
#[test]
fn the_file_has_it_once_one_lets_go() {
    let path = file("kept");
    let mut other = Mapping::default();
    other.change("links", |of| of.push(Surface::whole("x".to_string())));
    other.keep(&path).unwrap();
    let mut table = Table::new(&path);
    table.presses(NEW);
    let kept = Mapping::of(&path).unwrap();
    assert_eq!(&kept, table.mapper.mapping());
    assert_eq!(kept.surfaces("links"), other.surfaces("links"));
    let [from, to] = [[0.0, 0.0], [0.2, 0.2]].map(|at| table.at(Side::Wall, at));
    table.takes(from, to);
    assert_eq!(Mapping::of(&path).unwrap(), kept);
    table.lets_go(to);
    assert_ne!(Mapping::of(&path).unwrap(), kept);
    assert_eq!(&Mapping::of(&path).unwrap(), table.mapper.mapping());
    let next = Table::new(&path);
    assert_eq!(next.mapper.mapping(), table.mapper.mapping());
}

/// A file that nobody can read stays as it is until one says that it may go.
#[test]
fn a_file_that_nobody_reads_stays() {
    let path = file("unread");
    std::fs::write(&path, "hours of work").unwrap();
    let mut table = Table::new(&path);
    table.presses(NEW);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hours of work");
    table.presses(REPLACES);
    assert_eq!(&Mapping::of(&path).unwrap(), table.mapper.mapping());
}

/// What cannot be written stays, also where the program begins again, one is told so, and it is tried again by itself.
#[test]
fn what_cannot_be_written_is_written_later() {
    let path = file("later");
    let folder = path.parent().unwrap();
    let mut table = Table::new(&path);
    std::fs::remove_dir_all(folder).unwrap();
    table.presses(NEW);
    assert!(table.mapper.problem().is_some());
    let made = table.surfaces().to_vec();
    table.mapper.begins();
    table.settles();
    assert_eq!(table.surfaces(), made);
    std::fs::create_dir_all(folder).unwrap();
    (0..150).for_each(|_| table.frame(Vec::new()));
    assert_eq!(table.mapper.problem(), None);
    assert_eq!(&Mapping::of(&path).unwrap(), table.mapper.mapping());
}

/// What someone else has written for another output meanwhile stays.
#[test]
fn another_window_keeps_its_output() {
    let path = file("two");
    let [mut one, mut two] = [Table::new(&path), Table::new(&path)];
    two.mapper.is_of(Some("rechts".to_string()));
    one.presses(NEW);
    two.presses(NEW);
    one.presses(NEW);
    let kept = Mapping::of(&path).unwrap();
    assert_eq!(kept.surfaces("wand").len(), 2);
    assert_eq!(kept.surfaces("rechts").len(), 1);
    assert_eq!(one.mapper.mapping(), &kept);
}

/// While a program begins again there is no output for a moment, and the picture before is still to be seen: it lies on
/// the wall as it did.
#[test]
fn the_wall_stays_while_a_program_begins_again() {
    let mut table = Table::new(&file("again"));
    table.presses(NEW);
    table.mapper.begins();
    table.mapper.is_of(None);
    assert!(!table.mapper.thrown().is_plain());
}

/// One goes back over what one sees, and not over another output.
#[test]
fn undo_stays_with_its_output() {
    let mut table = Table::new(&file("outputs"));
    table.presses(NEW);
    table.mapper.is_of(Some("rechts".to_string()));
    table.settles();
    table.presses(NEW);
    table.presses(UNDO);
    table.presses(UNDO);
    assert_eq!(table.mapper.mapping().surfaces("rechts"), []);
    assert_eq!(table.surfaces().len(), 1);
    table.mapper.is_of(Some("wand".to_string()));
    table.settles();
    table.presses(UNDO);
    assert_eq!(table.surfaces(), []);
}

/// Where the area goes away under the hand, or the output changes, what one drags stays where it is, as a step and in the
/// file.
#[test]
fn what_one_drags_is_let_go() {
    for is_another in [false, true] {
        let path = file("let-go");
        let mut table = Table::new(&path);
        table.presses(NEW);
        let [from, to] = [[0.0, 0.0], [0.2, 0.2]].map(|at| table.at(Side::Wall, at));
        table.takes(from, to);
        match is_another {
            true => table.mapper.is_of(Some("rechts".to_string())),
            false => table.is_seen = false,
        }
        table.frame(Vec::new());
        table.lets_go(to);
        assert!(is_near(table.corners(0, Side::Wall)[0], [0.2, 0.2]));
        assert_eq!(&Mapping::of(&path).unwrap(), table.mapper.mapping());
        table.is_seen = true;
        table.mapper.is_of(Some("wand".to_string()));
        table.settles();
        table.presses(UNDO);
        assert_eq!(table.surfaces(), [Surface::whole("1".to_string())]);
    }
}

/// The numbers of a grid go through others on the way to the one that one wants. Those take nothing of how it is bent, and
/// all of it is one step.
#[test]
fn the_grid_goes_straight_to_its_number() {
    let path = file("numbers");
    let mut bent = Surface::whole("a".to_string());
    bent.is_divided([4, 3]);
    bent.puts(Side::Wall, 7, [0.55, 0.4]);
    let mut made = Mapping::default();
    made.change("wand", |of| of.push(bent.clone()));
    made.keep(&path).unwrap();
    let mut table = Table::new(&path);
    table.presses("a");
    table.presses("4");
    for text in ["1", "2"] {
        table.frame(vec![Event::Text(text.to_string())]);
    }
    table.types(Key::Enter, Modifiers::NONE);
    let mut finer = bent.clone();
    finer.is_divided([12, 3]);
    assert!(finer.is_bent());
    assert_eq!(table.surfaces(), std::slice::from_ref(&finer));
    table.presses(UNDO);
    assert_eq!(table.surfaces(), [bent]);
}

/// An arrow at the edge moves nothing, so there is nothing to go back over; and Ctrl+Z goes back also over a button.
#[test]
fn only_what_changes_is_a_step() {
    let mut table = Table::new(&file("edge"));
    table.presses(NEW);
    let corner = table.at(Side::Picture, [0.0, 0.0]);
    table.drags(corner, corner);
    table.types(Key::ArrowLeft, Modifiers::NONE);
    for _ in 0..3 {
        table.types(Key::ArrowRight, Modifiers::NONE);
    }
    assert_ne!(table.surfaces(), [Surface::whole("1".to_string())]);
    table.types(Key::Z, Modifiers::COMMAND);
    assert_eq!(table.surfaces(), [Surface::whole("1".to_string())]);
    table.presses(GONE);
    assert_eq!(table.surfaces(), []);
    table.types(Key::Z, Modifiers::COMMAND);
    assert_eq!(table.surfaces(), [Surface::whole("1".to_string())]);
}

/// The test grid stands on the wall in the place of the picture, with the name of each surface, and no finger touches
/// anything there.
#[test]
fn the_test_grid_takes_the_place_of_the_picture() {
    let mut table = Table::new(&file("grid"));
    table.presses(GRID);
    // On the left the picture is still there.
    assert_eq!(table.meshes.len(), 1);
    assert!(table.mapper.thrown().has_a_grid());
    assert_eq!(table.mapper.thrown().back([0.5, 0.5]), None);
    assert!(!table.mapper.thrown().without_a_grid().has_a_grid());
    table.presses(GRID);
    assert_eq!(table.meshes.len(), 2);
    assert_eq!(table.mapper.thrown().back([0.5, 0.5]), Some([0.5, 0.5]));
}

/// A finger on the wall is at the place of the picture that is seen there; where two surfaces lie over one another, at
/// that of the one in front, and beside them nowhere.
#[test]
fn the_wall_leads_back_to_the_picture() {
    let path = file("back");
    let mut made = Mapping::default();
    let mut whole = Surface::whole("a".to_string());
    whole.moves(Side::Wall, [0.5, 0.0]);
    let mut small = Surface::middle("b".to_string());
    small.moves(Side::Picture, [-0.3, -0.3]);
    made.change("wand", |of| of.extend([whole, small]));
    made.keep(&path).unwrap();
    let table = Table::new(&path);
    let back = |at| table.mapper.thrown().back(at);
    assert!(is_near(back([1.2, 0.5]).unwrap(), [0.7, 0.5]));
    assert!(is_near(back([0.5, 0.5]).unwrap(), [0.2, 0.2]));
    assert_eq!(back([0.1, 0.5]), None);
}

/// Around a surface it fades within a pixel, outside of it, whichever way round its corners go.
#[test]
fn the_seam_lies_outside() {
    for is_mirrored in [false, true] {
        let path = file("seam");
        let mut surface = Surface::middle("a".to_string());
        if is_mirrored {
            // On the wall itself, as behind a screen.
            for (k, x) in [(0, 0.5), (2, 0.5), (1, 0.3), (3, 0.3), (0, 0.7), (2, 0.7)] {
                let at = surface.points(Side::Wall)[k];
                surface.puts(Side::Wall, k, [x, at[1]]);
            }
        }
        let mut made = Mapping::default();
        made.change("wand", |of| of.push(surface));
        made.keep(&path).unwrap();
        let table = Table::new(&path);
        let mesh = &table.meshes[1];
        let (lit, seam): (Vec<&Vertex>, Vec<&Vertex>) = mesh
            .vertices
            .iter()
            .partition(|of| of.color == Color32::WHITE);
        let inside = Rect::from_points(&lit.iter().map(|of| of.pos).collect::<Vec<_>>());
        assert!(!seam.is_empty());
        for of in seam {
            assert_eq!(of.color, Color32::TRANSPARENT);
            assert!(!inside.contains(of.pos) && inside.expand(1.01).contains(of.pos));
        }
    }
}

fn beam(number: usize) -> Beam {
    let output = "wand".to_string();
    Beam { output, number }
}

/// Two projectors that throw one picture: a button shares it out, each has its own surfaces in the file, and one goes back
/// over that where one sees it. What the other one throws changes at once, though one does not see it.
#[test]
fn two_projectors_share_a_picture() {
    let file = file("shared");
    let mut table = Table::new(&file);
    assert!(!table.has(BESIDE), "one projector shares with nobody");
    let beams = vec![beam(1), beam(2)];
    table.wall = Wall {
        shared: beams.iter().map(|of| (of.clone(), [1920, 1080])).collect(),
        beams,
    };
    table.settles();
    let before = table.mapper.throws(&beam(2));
    assert!(before.is_plain());
    table.presses(BESIDE);
    let of = |table: &Table, name: &str| table.mapper.mapping().surfaces(name).to_vec();
    let (left, right) = (of(&table, "wand"), of(&table, "wand 2"));
    assert_eq!((left.len(), right.len()), (1, 1));
    let (l, r) = (left[0].soft(), right[0].soft());
    assert!(l[1] > 0.0 && l[1] == r[3], "{l:?} {r:?}");
    assert_eq!([l[0], l[2], l[3], r[0], r[1], r[2]], [0.0; 6]);
    assert!(!table.mapper.throws(&beam(2)).is(&before));
    let same = table.mapper.throws(&beam(2));
    assert!(same.is(&table.mapper.throws(&beam(2))), "nothing changed");
    assert_eq!(Mapping::of(&file).as_ref(), Ok(table.mapper.mapping()));

    // One chooses the other one. What was one step for both goes back for both.
    table.presses("wand 2");
    assert_eq!(table.chosen, Some(beam(2)));
    table.mapper.is_of(Some("wand 2".to_string()));
    table.settles();
    assert!(table.mapper.throws(&beam(2)).is(table.mapper.thrown()));
    table.presses(UNDO);
    assert_eq!(table.mapper.mapping(), &Mapping::default());

    // What one has done with one of them since stays when one goes back at the other.
    table.presses(BESIDE);
    table.presses(NEW);
    let sees = |table: &mut Table, name: &str| {
        table.mapper.is_of(Some(name.to_string()));
        table.settles();
    };
    sees(&mut table, "wand");
    for _ in 0..2 {
        table.presses(UNDO);
        assert_eq!(
            (of(&table, "wand").len(), of(&table, "wand 2").len()),
            (0, 2)
        );
    }
    sees(&mut table, "wand 2");
    table.presses(UNDO);
    assert_eq!(of(&table, "wand 2"), right);
    table.presses(UNDO);
    assert_eq!(table.mapper.mapping(), &Mapping::default());
}

/// The edges become soft where the parts of the picture overlap, after one has moved them, and hard where they do not any
/// more.
#[test]
fn edges_become_soft_where_they_overlap() {
    let mut table = Table::new(&file("softens"));
    let beams = vec![beam(1), beam(2)];
    table.wall = Wall {
        shared: beams.iter().map(|of| (of.clone(), [1024, 768])).collect(),
        beams,
    };
    table.settles();
    table.presses(BESIDE);
    let wide = |table: &Table| table.surfaces()[0].soft()[1];
    let before = wide(&table);
    // The right edge of the first part goes to the left, first a little and then as far as nothing overlaps.
    for (to, is_soft) in [(0.5, true), (0.3, false)] {
        for k in [1, 2] {
            let [x, y] = table.corners(0, Side::Picture)[k];
            assert!(x > to);
            table.drags(
                table.at(Side::Picture, [x, y]),
                table.at(Side::Picture, [to, y]),
            );
        }
        table.settles();
        table.presses(SOFTENS);
        assert_eq!(wide(&table) > 0.0, is_soft);
        assert!(wide(&table) < before);
    }
}

/// How soft an edge is one can say as a number, too, and all that one does with it at once is one step.
#[test]
fn an_edge_is_as_soft_as_one_says() {
    let mut table = Table::new(&file("soft"));
    table.presses(NEW);
    table.presses(SOFT);
    assert!(table.has("curve of the projector"));
    let numbers = |table: &Table| -> Vec<Rect> {
        let numbers = table.texts.iter().filter(|(of, _)| of.ends_with(" %"));
        numbers.map(|(_, at)| *at).collect()
    };
    let at = numbers(&table)[1].center();
    table.takes(at, at + Vec2::new(60.0, 0.0));
    table.frame(vec![Event::PointerMoved(at + Vec2::new(120.0, 0.0))]);
    table.lets_go(at + Vec2::new(120.0, 0.0));
    table.settles();
    let soft = table.surfaces()[0].soft();
    assert!(
        soft[1] > 0.0 && soft[0] == 0.0 && soft[2] == 0.0 && soft[3] == 0.0,
        "{soft:?}"
    );
    // The wall shows it on the right, and nothing else changes there.
    let faint = |mesh: &Mesh| {
        let faint = mesh
            .vertices
            .iter()
            .filter(|of| of.color.a() < 255 && of.color.a() > 0);
        faint.map(|of| of.pos.x).fold(f32::MAX, f32::min)
    };
    let wall = table.at(Side::Wall, [0.5, 0.0]).x;
    let wide = table.meshes.iter().map(faint).fold(f32::MAX, f32::min);
    assert!(wide > wall && wide < f32::MAX, "{wide}");
    table.types(Key::Escape, Modifiers::NONE);
    table.settles();
    table.presses(UNDO);
    assert_eq!(table.surfaces()[0].soft(), [0.0; 4]);
    assert_eq!(table.surfaces().len(), 1);
}

/// What one has measured on the wall stays there when the program says that the picture lies otherwise on its output, and so
/// does the test grid.
#[test]
fn a_mapping_stays_where_the_picture_lies_otherwise() {
    let place = Rect::from_min_size(Pos2::ZERO, SIZE);
    let stands = |thrown: &Thrown, fit| {
        let size = PICTURE_SIZE;
        thrown.stands(Format { size, fit }, place, 1.0)
    };
    let bare = Thrown::default();
    let whole = stands(&bare, Fit::Contain);
    let surfaces = [Surface::whole("a".to_string())];
    let mapped = Thrown::of("wand", &surfaces, false, None);
    let grid = Thrown::of("wand", &[], true, None);
    for fit in [Fit::Contain, Fit::Cover, Fit::Stretch] {
        assert_eq!(stands(&mapped, fit), whole);
        assert_eq!(stands(&grid, fit), whole);
        assert_eq!(stands(&bare, fit) == whole, fit == Fit::Contain);
    }
}
