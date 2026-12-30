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
    Graph,
    Text,
    Versions,
    Picture,
    Mapping,
    Controls,
    Cues,
    Log,
}

impl Area {
    pub const ALL: [Area; 8] = [
        Area::Graph,
        Area::Text,
        Area::Versions,
        Area::Picture,
        Area::Mapping,
        Area::Controls,
        Area::Cues,
        Area::Log,
    ];

    /// What stands on its tab.
    pub fn title(self) -> &'static str {
        match self {
            Area::Graph => "graph",
            Area::Text => "text",
            Area::Versions => "versions",
            Area::Picture => "picture",
            Area::Mapping => "mapping",
            Area::Controls => "controls",
            Area::Cues => "cues",
            Area::Log => "log",
        }
    }
}

/// How the picture and the Controls below it share their height at first, and so the graph and the text.
const ABOVE: [f32; 2] = [0.6, 0.4];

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
    /// The areas as this text says it, which `text` gave; none where it does not say it of each one. Only the graph, the
    /// text of the program, the mapping, the cues, the log and the versions may be missing, which a window before this one did
    /// not have: the graph comes beside the others, the text under a tab behind the graph, the mapping under one behind the
    /// picture, and the cues, the log and the versions under one behind the Controls.
    pub fn read(text: &str) -> Option<Areas> {
        let text = text.replace('(', " ( ").replace(')', " ) ");
        let mut words = text.split_whitespace();
        let mut tiles = Tiles::default();
        let mut root = read(&mut tiles, words.next()?, &mut words, 0)?;
        if words.next().is_some() {
            return None;
        }
        if tiles.find_pane(&Area::Graph).is_none() {
            let graph = alone(&mut tiles, Area::Graph);
            root = beside(&mut tiles, graph, root);
        }
        if tiles.find_pane(&Area::Text).is_none() {
            behind(&mut tiles, Area::Graph, Area::Text);
        }
        if tiles.find_pane(&Area::Mapping).is_none() {
            behind(&mut tiles, Area::Picture, Area::Mapping);
        }
        if tiles.find_pane(&Area::Cues).is_none() {
            behind(&mut tiles, Area::Controls, Area::Cues);
        }
        if tiles.find_pane(&Area::Log).is_none() {
            behind(&mut tiles, Area::Controls, Area::Log);
        }
        if tiles.find_pane(&Area::Versions).is_none() {
            behind(&mut tiles, Area::Controls, Area::Versions);
        }
        let is_once = |area: &Area| {
            let there = |of: &&Tile<Area>| matches!(of, Tile::Pane(there) if there == area);
            tiles.tiles().filter(there).count() == 1
        };
        Area::ALL.iter().all(is_once).then(|| Areas {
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

    /// Brings an area to the front, if it lies behind another one.
    pub fn brings(&mut self, area: Area) {
        if let Some(tree) = &mut self.tree {
            tree.make_active(|_, tile| matches!(tile, Tile::Pane(of) if *of == area));
        }
    }

    /// Shows each of these areas where it is, and takes what one does with them. Any other has nothing to show just now:
    /// it is not seen, and comes back where it was.
    pub fn show(&mut self, ui: &mut Ui, seen: &[Area], mut shows: impl FnMut(Area, &mut Ui)) {
        if self.tree.is_none() {
            self.tree = Some(at_first());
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
        let mut shown = Shown { shows: &mut shows };
        tree.ui(&mut shown, ui);
        // Else it tidies up only in the next frame, and until then `text` says what an area leaves behind.
        tree.simplify(&shown.simplification_options());
    }
}

/// As a window begins (ADR-0155 sentence 1): the graph with the text below it, and beside them the picture with the
/// Controls, the mapping under a tab behind the picture, and the cues, the log and the versions under one behind the
/// Controls. Not behind the text, which is alone: what one drags to an edge of areas that lie over each other goes under
/// the tab of the one in front, and there it would be gone as soon as one looks at the versions.
fn at_first() -> Tree<Area> {
    let mut tiles = Tiles::default();
    let [left, right] = [[Area::Graph, Area::Text], [Area::Picture, Area::Controls]].map(|of| {
        let areas = of.map(|area| alone(&mut tiles, area));
        let mut column = Linear::new(LinearDir::Vertical, areas.to_vec());
        for (tile, part) in areas.into_iter().zip(ABOVE) {
            column.shares.set_share(tile, part);
        }
        tiles.insert_container(column)
    });
    behind(&mut tiles, Area::Picture, Area::Mapping);
    let root = beside(&mut tiles, left, right);
    behind(&mut tiles, Area::Controls, Area::Cues);
    behind(&mut tiles, Area::Controls, Area::Log);
    behind(&mut tiles, Area::Controls, Area::Versions);
    Tree::new(id(), root, tiles)
}

/// Two tiles beside each other, as wide.
fn beside(tiles: &mut Tiles<Area>, left: TileId, right: TileId) -> TileId {
    tiles.insert_container(Linear::new(LinearDir::Horizontal, vec![left, right]))
}

/// Puts an area where another one is, behind that.
fn behind(tiles: &mut Tiles<Area>, front: Area, area: Area) {
    let Some(front) = tiles.find_pane(&front) else {
        return;
    };
    let area = tiles.insert_pane(area);
    let parent = tiles.parent_of(front);
    if let Some(Tile::Container(of)) = parent.and_then(|of| tiles.get_mut(of)) {
        of.add_child(area);
    }
}

/// An area under a tab of its own.
fn alone(tiles: &mut Tiles<Area>, area: Area) -> TileId {
    let area = tiles.insert_pane(area);
    tiles.insert_tab_tile(vec![area])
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

    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions {
            // It is the tab by which one drags an area.
            all_panes_must_have_tabs: true,
            ..SimplificationOptions::default()
        }
    }
}
