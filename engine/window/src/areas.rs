//! The areas of the window, and where one has put them: one drags an area by its tab to another place, changes its size
//! at its edge, or lays it over another one, so that a tab brings each to the front (ADR-0163).

use egui::{Id, Ui, WidgetText};
use egui_tiles::{
    Behavior, Container, Linear, LinearDir, SimplificationOptions, Tabs, Tile, TileId, Tiles, Tree,
    UiResponse,
};

/// What stands in an area of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Picture,
    Controls,
}

impl Area {
    const ALL: [Area; 2] = [Area::Picture, Area::Controls];

    /// What stands on its tab.
    pub fn title(self) -> &'static str {
        match self {
            Area::Picture => "picture",
            Area::Controls => "controls",
        }
    }
}

/// How wide the Controls are at first, in points, but never more than half of the window.
const SIDE: f32 = 280.0;

/// Where each area is. That belongs to the window, and not to the program that performs in it.
#[derive(Default)]
pub struct Areas {
    /// None before they are shown for the first time.
    tree: Option<Tree<Area>>,
    /// The areas that are not seen and lay in front of others before.
    in_front: Vec<Area>,
    /// How they lay at first, in the words of `text`; none where they were moved before.
    first: Option<String>,
}

impl Areas {
    /// The areas as this text says it, which `text` gave; none where it does not say it of each one.
    pub fn read(text: &str) -> Option<Areas> {
        let text = text.replace('(', " ( ").replace(')', " ) ");
        let mut words = text.split_whitespace();
        let mut tiles = Tiles::default();
        let root = read(&mut tiles, words.next()?, &mut words, 0)?;
        let is_once = |area: &Area| {
            let there = |of: &&Tile<Area>| matches!(of, Tile::Pane(there) if there == area);
            tiles.tiles().filter(there).count() == 1
        };
        let is_whole = words.next().is_none() && Area::ALL.iter().all(is_once);
        is_whole.then(|| Areas {
            tree: Some(Tree::new(id(), root, tiles)),
            ..Areas::default()
        })
    }

    /// Where the areas are, as a text of one line; none where they lie as at first.
    pub fn text(&self) -> Option<String> {
        let text = self.said()?;
        (self.first.as_ref() != Some(&text)).then_some(text)
    }

    fn said(&self) -> Option<String> {
        let tree = self.tree.as_ref()?;
        Some(said(&tree.tiles, tree.root()?, &self.in_front))
    }

    /// Lays the areas as at first.
    pub fn reset(&mut self) {
        *self = Areas::default();
    }

    /// Shows each of these areas where it is, and takes what one does with them. Any other has nothing to show just now:
    /// it is not seen, and comes back where it was.
    pub fn show(&mut self, ui: &mut Ui, seen: &[Area], mut shows: impl FnMut(Area, &mut Ui)) {
        if self.tree.is_none() {
            self.tree = Some(at_first(ui.available_width()));
            self.first = self.said();
        }
        let Some(tree) = &mut self.tree else {
            return;
        };
        for area in Area::ALL {
            let Some(tile) = tree.tiles.find_pane(&area) else {
                continue;
            };
            let is_seen = seen.contains(&area);
            if is_seen == tree.is_visible(tile) {
                continue;
            }
            tree.set_visible(tile, is_seen);
            // Meanwhile another one of its tabs comes to the front.
            let tabs = tree.tiles.parent_of(tile);
            if let Some(Tile::Container(Container::Tabs(tabs))) =
                tabs.and_then(|of| tree.tiles.get_mut(of))
            {
                if !is_seen && tabs.is_active(tile) {
                    self.in_front.push(area);
                } else if is_seen && self.in_front.contains(&area) {
                    tabs.set_active(tile);
                }
            }
            if is_seen {
                self.in_front.retain(|of| *of != area);
            }
        }
        // One alone has no other place to go to, so it needs no tab.
        let has_tabs = seen.len() > 1;
        let shows = &mut shows;
        let mut shown = Shown { shows, has_tabs };
        tree.ui(&mut shown, ui);
        // Else it tidies up only in the next frame, and until then `text` says what an area leaves behind.
        tree.simplify(&shown.simplification_options());
    }
}

/// As a window of this width begins: the Controls beside the picture (ADR-0155 sentence 1).
fn at_first(width: f32) -> Tree<Area> {
    let mut tiles = Tiles::default();
    let beside = [Area::Picture, Area::Controls].map(|area| {
        let area = tiles.insert_pane(area);
        tiles.insert_tab_tile(vec![area])
    });
    let picture = 1.0 - (SIDE / width).min(0.5);
    let beside = Linear::new_binary(LinearDir::Horizontal, beside, picture);
    let root = tiles.insert_container(beside);
    Tree::new(id(), root, tiles)
}

fn id() -> Id {
    Id::unique("areas")
}

/// Says where the areas of a tile are: `(beside 3 (tabs 1 picture) 1 (tabs 1 controls))` gives the picture three times the
/// width of the Controls. `above` does so with the height, and `tabs` begins with the number of the one in front.
fn said(tiles: &Tiles<Area>, tile: TileId, in_front: &[Area]) -> String {
    let within = |of: &TileId| said(tiles, *of, in_front);
    match tiles.get(tile) {
        Some(Tile::Pane(area)) => area.title().to_string(),
        Some(Tile::Container(Container::Linear(of))) => {
            let word = match of.dir {
                LinearDir::Horizontal => "beside",
                LinearDir::Vertical => "above",
            };
            let part = |tile: &TileId| format!(" {} {}", of.shares[*tile], within(tile));
            format!(
                "({word}{})",
                of.children.iter().map(part).collect::<String>()
            )
        }
        Some(Tile::Container(of)) => {
            // One that has nothing to show just now comes to the front again, if it was there.
            let is_kept = |of: &&TileId| tiles.get_pane(of).is_some_and(|of| in_front.contains(of));
            let is_active = |tile: &&TileId| match of {
                Container::Tabs(tabs) => tabs.is_active(**tile),
                _ => false,
            };
            let children: Vec<&TileId> = of.children().collect();
            let front = children.iter().position(is_kept);
            let front = front.or_else(|| children.iter().position(is_active));
            let titles = children.iter().map(|of| format!(" {}", within(of)));
            let front = front.unwrap_or_default() + 1;
            format!("(tabs {front}{})", titles.collect::<String>())
        }
        None => String::new(),
    }
}

/// How deep tiles can lie in each other in a text; no window needs as many.
const DEPTH: usize = 16;

/// The most that a text gives a tile as its part of a width or height, and what it gives at least is as far below 1. The
/// mouse comes to neither, and egui stops where the parts are so far apart that it reckons with NaN.
const MOST: f32 = 1e3;

/// Reads the tile that begins with this word.
fn read<'a>(
    tiles: &mut Tiles<Area>,
    word: &str,
    words: &mut impl Iterator<Item = &'a str>,
    depth: usize,
) -> Option<TileId> {
    if word != "(" {
        let area = Area::ALL.into_iter().find(|of| of.title() == word)?;
        return Some(tiles.insert_pane(area));
    }
    if depth == DEPTH {
        return None;
    }
    let mut children = Vec::new();
    let dir = match words.next()? {
        "beside" => LinearDir::Horizontal,
        "above" => LinearDir::Vertical,
        "tabs" => {
            let front: usize = words.next()?.parse().ok()?;
            loop {
                match words.next()? {
                    ")" => break,
                    word => children.push(read(tiles, word, words, depth + 1)?),
                }
            }
            let front = *children.get(front.checked_sub(1)?)?;
            let mut tabs = Tabs::new(children);
            tabs.set_active(front);
            return Some(tiles.insert_container(tabs));
        }
        _ => return None,
    };
    let mut parts = Vec::new();
    loop {
        match words.next()? {
            ")" => break,
            part => {
                let part: f32 = part.parse().ok().filter(|of: &f32| !of.is_nan())?;
                let word = words.next()?;
                let tile = read(tiles, word, words, depth + 1)?;
                parts.push((tile, part));
            }
        }
    }
    let mut of = Linear::new(dir, parts.iter().map(|(tile, _)| *tile).collect());
    for (tile, part) in parts {
        of.shares.set_share(tile, part.clamp(1.0 / MOST, MOST));
    }
    Some(tiles.insert_container(of))
}

/// What stands on the tab of a tile: its area, or those that lie in it.
fn title(tiles: &Tiles<Area>, tile: TileId) -> String {
    match tiles.get(tile) {
        Some(Tile::Pane(area)) => area.title().to_string(),
        Some(Tile::Container(of)) => {
            let seen = of.children().filter(|of| tiles.is_visible_in_layout(**of));
            let titles: Vec<String> = seen.map(|of| title(tiles, *of)).collect();
            titles.join(", ")
        }
        None => String::new(),
    }
}

struct Shown<'a> {
    shows: &'a mut dyn FnMut(Area, &mut Ui),
    has_tabs: bool,
}

impl Behavior<Area> for Shown<'_> {
    fn tab_title_for_pane(&mut self, area: &Area) -> WidgetText {
        area.title().into()
    }

    fn tab_title_for_tile(&mut self, tiles: &Tiles<Area>, tile: TileId) -> WidgetText {
        title(tiles, tile).into()
    }

    fn pane_ui(&mut self, ui: &mut Ui, _: TileId, area: &mut Area) -> UiResponse {
        (self.shows)(*area, ui);
        UiResponse::None
    }

    fn is_tab_bar_visible(&self, _: TileId, _: &Tabs) -> bool {
        self.has_tabs
    }

    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions {
            // It is the tab by which one drags an area.
            all_panes_must_have_tabs: true,
            ..SimplificationOptions::default()
        }
    }
}
