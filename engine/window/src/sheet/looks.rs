//! What the expressions give while the program runs, or what they cost, over the graph: a word beside the output of each
//! node, and more of the one over which the hand rests. It takes no click, so a node is chosen and held as without it.

use std::time::Duration;

use egui::{
    Color32, CornerRadius, FontId, Id, LayerId, Order, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2,
};
use fugator::cost::Costs;
use fugator::glance::Looked;
use fugator::graph::look::GROUND;
use fugator::graph::{
    Layout, Said, cost_at, cost_in_lines, costs, in_a_word, in_lines, looked_at, values,
};

use super::{Brush, Drawn, LEGIBLE, colour};

/// How long the hand rests over a node before one sees more of its value.
const RESTS: Duration = Duration::from_millis(350);

/// The size of the letters that say more, however large the graph is shown, and the room around them.
const LETTERS: f32 = 12.0;
const AROUND: f32 = 7.0;

/// How wide a letter of the words is where the graph has its own size.
const SMALL: f32 = 6.2;

/// What the nodes say.
#[derive(Clone, Copy)]
pub(super) enum Shown<'s> {
    Values(&'s [Looked]),
    Costs(&'s Costs),
}

/// The word of each node, unless the letters are too small to be read.
pub(super) fn draws(drawn: &Drawn, layout: &Layout, shown: Shown<'_>, brush: &Brush) {
    if brush.view.scale * SMALL >= LEGIBLE {
        let marks = match shown {
            Shown::Values(looked) => values(&drawn.graph, layout, looked),
            Shown::Costs(of) => costs(&drawn.graph, layout, of),
        };
        marks.iter().for_each(|mark| brush.draw(mark, None));
    }
}

/// What there is to say of this node beside its word; nothing where the word has said all.
fn lines(drawn: &Drawn, node: usize, shown: Shown<'_>) -> Option<Vec<Said>> {
    match shown {
        Shown::Values(looked) => {
            let looked = looked_at(&drawn.graph, node, looked)?;
            let lines = in_lines(looked);
            let has_said_all =
                lines.len() == 1 && lines[0].text == in_a_word(looked, usize::MAX).text;
            (!has_said_all).then_some(lines)
        }
        Shown::Costs(costs) => {
            let (cost, _) = cost_at(&drawn.graph, node, costs)?;
            Some(cost_in_lines(cost, costs.tick))
        }
    }
}

/// More of this node, beside it.
pub(super) fn says_more(drawn: &Drawn, (node, shown): (usize, Shown<'_>), brush: &Brush, ui: &Ui) {
    let Some(lines) = lines(drawn, node, shown) else {
        return;
    };
    let rests = ui.input(|input| input.pointer.time_since_last_movement());
    if let Some(left) = RESTS.checked_sub(Duration::from_secs_f32(rests.max(0.0)))
        && !left.is_zero()
    {
        ui.ctx().request_repaint_after(left);
        return;
    }
    let above = LayerId::new(Order::Tooltip, Id::unique("the value of a node"));
    let painter = ui.ctx().layer_painter(above).with_clip_rect(brush.place);
    let font = FontId::monospace(LETTERS);
    let lines = lines.into_iter().map(|line| {
        let of = colour(line.letters.colour);
        painter.layout_no_wrap(line.text, font.clone(), of)
    });
    let lines: Vec<_> = lines.collect();
    let wide = lines.iter().map(|line| line.size().x).fold(0.0, f32::max);
    let high: f32 = lines.iter().map(|line| line.size().y).sum();
    let size = Vec2::new(wide, high) + Vec2::splat(2.0 * AROUND);
    // Beside the node, so that its own words stay to be read, and wholly in the area.
    let node = brush.rect(&drawn.layout.seen.head(&drawn.graph, node));
    let within = brush.place.shrink(4.0);
    let right = node.right() + 10.0;
    let x = match right + size.x <= within.right() {
        true => right,
        false => (node.left() - 10.0 - size.x).max(within.left()),
    };
    let y = node.top().min(within.bottom() - size.y).max(within.top());
    let at = Rect::from_min_size(Pos2::new(x, y), size);
    let edge = Stroke::new(1.0, Color32::from_gray(0x6d));
    let round = CornerRadius::same(5);
    painter.rect(at, round, colour(GROUND), edge, StrokeKind::Middle);
    let mut line_at = at.min + Vec2::splat(AROUND);
    for line in lines {
        let next = line.size().y;
        painter.galley(line_at, line, Color32::PLACEHOLDER);
        line_at.y += next;
    }
}
