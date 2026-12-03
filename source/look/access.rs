//! What screen readers get besides each control's name: a timeline's place with a frame each way,
//! a dialog as a dialog, egui's splitter in the window's language, and the window in the order it
//! is read.

use std::collections::HashMap;

use egui::accesskit::{Action, Live, Node, NodeId, Rect as Area, TreeUpdate};

use super::*;
use crate::language::TOUCH;
use crate::t;

/// A timeline for screen readers: a slider named `name` over `total` seconds, at `at`, that reads
/// as `value` (its time and frame), with one frame each way (`frame` seconds) for their adjust
/// gestures, TalkBack's swipe up or down or a key in Narrator and Orca. Returns the frames asked
/// for since the frame before: more than 0 forward, less than 0 back.
///
/// TalkBack reads a slider's name and not its text, and reads a number as it is: on a touch screen
/// the time and frame go in the name ("Position in the recording: 0:04.500, frame 271") and the
/// value is left empty, so that Android is not given the seconds as a range either.
pub fn timeline(ui: &Ui, response: &Response, name: &str, at: f64, total: f64, frame: f64, value: &str) -> i64 {
    let (name, value) = if TOUCH { (t!("name-value", what = name, value = value), String::new()) } else { (name.to_owned(), value.to_owned()) };
    response.widget_info(|| {
        let mut info = WidgetInfo::slider(true, at, &name);
        info.current_text_value = Some(value.clone());
        info
    });
    ui.ctx().accesskit_node_builder(response.id, |n| {
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(total.max(at));
        if frame > 0.0 {
            n.set_numeric_value_step(frame);
        }
        n.add_action(Action::Increment);
        n.add_action(Action::Decrement);
    });
    ui.input(|i| i.num_accesskit_action_requests(response.id, Action::Increment) as i64 - i.num_accesskit_action_requests(response.id, Action::Decrement) as i64)
}

/// The time field `response` named `name` for screen readers. On a touch screen, while it is not
/// being edited, its time goes in its name with its value left empty ("Position: 0:04.967"):
/// TalkBack reads an edit box's text change wherever it is, from the first character that changed
/// ("5.000" when the playhead moves on to 0:05.000), ahead of the timeline's own announcement.
pub fn time_field(ui: &Ui, response: &Response, name: &str) {
    let editing = response.has_focus();
    ui.ctx().accesskit_node_builder(response.id, |n| {
        if TOUCH && !editing {
            let time = n.value().unwrap_or_default().to_owned();
            n.set_label(t!("name-value", what = name, value = time));
            n.set_value("");
        } else {
            n.set_label(name);
        }
    });
}

/// On a touch screen, timeline `response` is read again whenever its place changes while `still`
/// (the playhead stopped): after TalkBack's swipe up or down on either timeline, a frame button or
/// a part's row, and once when playing stops. Not while playing, when it changes every frame.
pub fn heard_when_moved(ui: &Ui, response: &Response, still: bool) {
    if TOUCH && still {
        ui.ctx().accesskit_node_builder(response.id, |n| n.set_live(Live::Polite));
    }
}

/// `ui` read as a dialog named `title` that keeps screen readers in it while it is open.
pub fn dialog(ui: &Ui, title: &str) {
    ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
        n.set_role(Role::Dialog);
        n.set_modal();
        n.set_label(title);
    });
}

/// The window in the order it is read, before egui's description of it goes to any screen reader
/// (Narrator, NVDA, Orca, TalkBack): see [`in_reading_order`].
pub struct ReadingOrder;

impl egui::Plugin for ReadingOrder {
    fn debug_name(&self) -> &'static str {
        "reading order"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        if let Some(update) = output.platform_output.accesskit_update.as_mut() {
            in_reading_order(update);
            for (_, node) in &mut update.nodes {
                splitter(node);
            }
        }
    }
}

/// egui's splitter beside the right column, which egui names "Resize panel" in English and reads
/// as a fraction of the window: named in the window's language, its value the column's share
/// ("Right column width, 28 percent"); on a touch screen the share in the name, as for a timeline,
/// and read again when it changes. Without egui's click, which does nothing here (a double click
/// only opens a collapsible panel), so no screen reader offers it ("Double-tap to activate").
fn splitter(node: &mut Node) {
    if node.role() != Role::Splitter || node.label() != Some("Resize panel") {
        return;
    }
    let Some(share) = node.numeric_value() else { return };
    node.remove_action(Action::Click);
    let (name, value) = (t!("column-width-name"), t!("column-width-value", percent = (share * 100.0).round() as u32));
    if TOUCH {
        node.set_label(t!("name-value", what = name, value = value));
        node.set_value("");
        node.set_live(Live::Polite);
    } else {
        node.set_label(name);
        node.set_value(value);
    }
}

/// Each node's children as they are drawn, rows from the top and left to right in each row,
/// rather than in the order egui made them (side panels before the main one, a row laid out from
/// its right end first); an open dialog alone; and egui's unnamed scroll bars left out, since a
/// list scrolls to what a screen reader moves to.
pub fn in_reading_order(update: &mut TreeUpdate) {
    let at: HashMap<NodeId, usize> = update.nodes.iter().enumerate().map(|(i, (id, _))| (*id, i)).collect();
    let parent: HashMap<NodeId, NodeId> = update.nodes.iter().flat_map(|(id, n)| n.children().iter().map(move |c| (*c, *id))).collect();
    let mut areas = HashMap::new();
    for i in 0..update.nodes.len() {
        area(&update.nodes, &at, update.nodes[i].0, &mut areas);
    }
    let modal = update.nodes.iter().find(|(_, n)| n.is_modal() && !n.is_hidden()).map(|(id, _)| *id);
    let dialog = modal.map(|m| named(&mut update.nodes, &at, &parent, m));
    let outside = dialog.map(|d| outside(&update.nodes, &at, &parent, d)).unwrap_or_default();
    for (id, node) in &mut update.nodes {
        if outside.contains(id) || (node.role() == Role::ScrollBar && node.label().is_none_or(str::is_empty)) {
            node.set_hidden();
        }
        if node.children().len() > 1 {
            let sorted = reading(node.children(), &areas);
            node.set_children(sorted);
        }
    }
}

/// Where node `id` is drawn: its own box and all its children's, remembered in `memo`.
fn area(nodes: &[(NodeId, Node)], at: &HashMap<NodeId, usize>, id: NodeId, memo: &mut HashMap<NodeId, Option<Area>>) -> Option<Area> {
    if let Some(known) = memo.get(&id) {
        return *known;
    }
    memo.insert(id, None);
    let node = &nodes[*at.get(&id)?].1;
    let mut out = node.bounds();
    for &child in node.children() {
        if let Some(b) = area(nodes, at, child, memo) {
            out = Some(out.map_or(b, |a| a.union(b)));
        }
    }
    memo.insert(id, out);
    out
}

/// The dialog `modal` is read as: egui marks a modal's area as a dialog without a name, so the
/// name and the modal flag the app gave its content (`modal`) go up to that one, and screen readers
/// find one dialog, named; `modal` itself when there is no such area.
fn named(nodes: &mut [(NodeId, Node)], at: &HashMap<NodeId, usize>, parent: &HashMap<NodeId, NodeId>, modal: NodeId) -> NodeId {
    let mut up = parent.get(&modal).copied();
    while let Some(p) = up {
        let Some(&i) = at.get(&p) else { break };
        if nodes[i].1.role() == Role::Dialog && nodes[i].1.label().is_none() {
            let inner = &mut nodes[at[&modal]].1;
            let label = inner.label().map(str::to_owned);
            inner.set_role(Role::GenericContainer);
            inner.clear_modal();
            inner.clear_label();
            let outer = &mut nodes[i].1;
            outer.set_modal();
            outer.set_label(label.unwrap_or_default());
            return p;
        }
        up = parent.get(&p).copied();
    }
    modal
}

/// The nodes beside each one on the way from the root down to `modal`: all the window a dialog
/// covers.
fn outside(nodes: &[(NodeId, Node)], at: &HashMap<NodeId, usize>, parent: &HashMap<NodeId, NodeId>, modal: NodeId) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut here = modal;
    while let Some(&up) = parent.get(&here) {
        if let Some(&i) = at.get(&up) {
            out.extend(nodes[i].1.children().iter().copied().filter(|&c| c != here));
        }
        here = up;
    }
    out
}

/// A child where it is drawn: its place in egui's order, its id and its box.
type Placed = (usize, NodeId, Area);

/// A row of children: its top, its bottom and the children in it.
type Row = (f64, f64, Vec<Placed>);

/// `children` in reading order: rows from the top, a node joining the row above it when at least
/// half of the shorter of the two overlaps it, each row left to right; children drawn nowhere at
/// the end, in egui's order.
fn reading(children: &[NodeId], areas: &HashMap<NodeId, Option<Area>>) -> Vec<NodeId> {
    let mut placed: Vec<Placed> = Vec::new();
    let mut nowhere = Vec::new();
    for (k, &c) in children.iter().enumerate() {
        match areas.get(&c).copied().flatten() {
            Some(a) => placed.push((k, c, a)),
            None => nowhere.push(c),
        }
    }
    placed.sort_by(|a, b| a.2.y0.total_cmp(&b.2.y0).then(a.2.x0.total_cmp(&b.2.x0)).then(a.0.cmp(&b.0)));
    let mut rows: Vec<Row> = Vec::new();
    for item in placed {
        let (top, bottom) = (item.2.y0, item.2.y1);
        if let Some((row_top, row_bottom, row)) = rows.last_mut() {
            let overlap = row_bottom.min(bottom) - row_top.max(top);
            if overlap > 0.0 && overlap >= 0.5 * (bottom - top).min(*row_bottom - *row_top) {
                *row_top = row_top.min(top);
                *row_bottom = row_bottom.max(bottom);
                row.push(item);
                continue;
            }
        }
        rows.push((top, bottom, vec![item]));
    }
    let mut out = Vec::with_capacity(children.len());
    for (_, _, mut row) in rows {
        row.sort_by(|a, b| a.2.x0.total_cmp(&b.2.x0).then(a.0.cmp(&b.0)));
        out.extend(row.into_iter().map(|(_, id, _)| id));
    }
    out.extend(nowhere);
    out
}

#[cfg(test)]
mod tests {
    use egui::accesskit::{Role as R, TreeId, TreeInfo};

    use super::*;

    fn boxed(role: R, x: f64, y: f64, w: f64, h: f64) -> Node {
        let mut n = Node::new(role);
        n.set_bounds(Area::new(x, y, x + w, y + h));
        n
    }

    /// A window as egui builds it: the side panel before the main pane, the toolbar from its right
    /// end, the timelines before the picture.
    fn window() -> TreeUpdate {
        let mut root = Node::new(R::Window);
        root.set_children(vec![NodeId(1), NodeId(5), NodeId(6), NodeId(7)]);
        let mut toolbar = Node::new(R::GenericContainer);
        toolbar.set_children(vec![NodeId(2), NodeId(3), NodeId(4)]);
        let mut main = Node::new(R::Pane);
        main.set_children(vec![NodeId(8), NodeId(9), NodeId(10)]);
        let mut scroll = Node::new(R::ScrollBar);
        scroll.set_bounds(Area::new(1220.0, 60.0, 1226.0, 300.0));
        let mut side = boxed(R::Pane, 894.0, 52.0, 339.0, 548.0);
        side.set_children(vec![NodeId(11)]);
        TreeUpdate {
            nodes: vec![
                (NodeId(0), root),
                (NodeId(1), toolbar),
                (NodeId(2), boxed(R::Button, 1189.0, 10.0, 32.0, 32.0)),
                (NodeId(3), boxed(R::Button, 1082.0, 10.0, 95.0, 32.0)),
                (NodeId(4), boxed(R::Button, 12.0, 10.0, 88.0, 32.0)),
                (NodeId(5), side),
                (NodeId(6), boxed(R::Splitter, 890.0, 52.0, 6.0, 548.0)),
                (NodeId(7), main),
                (NodeId(8), boxed(R::Slider, 16.0, 429.0, 861.0, 56.0)),
                (NodeId(9), boxed(R::GenericContainer, 16.0, 338.0, 861.0, 48.0)),
                (NodeId(10), boxed(R::Video, 0.0, 52.0, 893.0, 285.0)),
                (NodeId(11), scroll),
            ],
            tree: Some(TreeInfo::new(NodeId(0))),
            tree_id: TreeId::ROOT,
            focus: NodeId(0),
        }
    }

    fn children(u: &TreeUpdate, id: u64) -> Vec<u64> {
        u.nodes.iter().find(|(n, _)| *n == NodeId(id)).unwrap().1.children().iter().map(|c| c.0).collect()
    }

    #[test]
    fn the_window_reads_as_it_is_drawn_top_down_and_left_to_right() {
        let mut u = window();
        in_reading_order(&mut u);
        assert_eq!(children(&u, 0), [1, 7, 6, 5], "toolbar, main pane, the splitter, the side panel");
        assert_eq!(children(&u, 1), [4, 3, 2], "Open, Export, More");
        assert_eq!(children(&u, 7), [10, 9, 8], "the picture, the transport row, the timeline");
        assert!(u.nodes[11].1.is_hidden(), "egui's unnamed scroll bar left out");
    }

    #[test]
    fn an_open_dialog_is_all_a_screen_reader_finds() {
        let mut u = window();
        let mut dialog = boxed(R::Dialog, 400.0, 150.0, 400.0, 300.0);
        dialog.set_modal();
        u.nodes.push((NodeId(12), dialog));
        u.nodes[0].1.push_child(NodeId(12));
        in_reading_order(&mut u);
        let hidden: Vec<u64> = u.nodes.iter().filter(|(_, n)| n.is_hidden()).map(|(id, _)| id.0).collect();
        assert_eq!(hidden, [1, 5, 6, 7, 11], "everything beside the dialog, and the scroll bar");
    }

    #[test]
    fn egui_s_unnamed_modal_area_takes_the_dialog_s_name() {
        let mut u = window();
        let mut area = Node::new(R::Dialog);
        area.set_children(vec![NodeId(13)]);
        let mut content = boxed(R::Dialog, 400.0, 150.0, 400.0, 300.0);
        content.set_modal();
        content.set_label("Keys");
        u.nodes.push((NodeId(12), area));
        u.nodes.push((NodeId(13), content));
        u.nodes[0].1.push_child(NodeId(12));
        in_reading_order(&mut u);
        let (outer, inner) = (&u.nodes[12].1, &u.nodes[13].1);
        assert!(outer.role() == R::Dialog && outer.is_modal() && outer.label() == Some("Keys"), "one dialog, named");
        assert!(inner.role() == R::GenericContainer && !inner.is_modal() && inner.label().is_none());
        assert!(u.nodes[1].1.is_hidden() && !outer.is_hidden(), "the window beside it left out");
    }
}
