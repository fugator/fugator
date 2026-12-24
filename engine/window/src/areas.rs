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
}

impl Areas {
    /// Shows each of these areas where it is, and takes what one does with them. Any other has nothing to show just now:
    /// it is not seen, and comes back where it was.
    pub fn show(&mut self, ui: &mut Ui, seen: &[Area], mut shows: impl FnMut(Area, &mut Ui)) {
        let width = ui.available_width();
        let tree = self.tree.get_or_insert_with(|| at_first(width));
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
        tree.ui(&mut Shown { shows, has_tabs }, ui);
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
    Tree::new(Id::unique("areas"), root, tiles)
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
