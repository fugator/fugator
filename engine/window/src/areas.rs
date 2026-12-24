//! The areas of the window, and where one has put them: one drags an area by its tab to another place, changes its size
//! at its edge, or lays it over another one, so that a tab brings each to the front (ADR-0163).

use egui::{Id, Ui, WidgetText};
use egui_tiles::{
    Behavior, Linear, LinearDir, SimplificationOptions, Tabs, TileId, Tiles, Tree, UiResponse,
};

/// What stands in an area of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Picture,
    Controls,
}

impl Area {
    /// What stands on its tab.
    pub fn title(self) -> &'static str {
        match self {
            Area::Picture => "picture",
            Area::Controls => "controls",
        }
    }
}

/// The part of the width that the picture takes at first.
const PICTURE: f32 = 0.78;

/// Where each area is.
pub struct Areas(Tree<Area>);

impl Default for Areas {
    /// As a window begins: the Controls beside the picture (ADR-0155 sentence 1).
    fn default() -> Areas {
        let mut tiles = Tiles::default();
        let beside = [Area::Picture, Area::Controls].map(|area| {
            let area = tiles.insert_pane(area);
            tiles.insert_tab_tile(vec![area])
        });
        let beside = Linear::new_binary(LinearDir::Horizontal, beside, PICTURE);
        let root = tiles.insert_container(beside);
        Areas(Tree::new(Id::unique("areas"), root, tiles))
    }
}

impl Areas {
    /// Whether this area has something to show. One that has nothing is not seen, and comes back where it was.
    pub fn has(&mut self, area: Area, has: bool) {
        if let Some(tile) = self.0.tiles.find_pane(&area) {
            self.0.set_visible(tile, has);
        }
    }

    /// Shows each area where it is, and takes what one does with them.
    pub fn show(&mut self, ui: &mut Ui, mut shows: impl FnMut(Area, &mut Ui)) {
        let tiles = &self.0.tiles;
        let areas = tiles.iter().filter(|(_, of)| of.is_pane());
        // One alone has no other place to go to, so it needs no tab.
        let has_tabs = areas.filter(|(tile, _)| tiles.is_visible(**tile)).count() > 1;
        let shows = &mut shows;
        self.0.ui(&mut Shown { shows, has_tabs }, ui);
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
