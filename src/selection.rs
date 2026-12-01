//! Which entities are selected, and how clicks and the selection box change that.
//!
//! Pure — no egui `Context`/`Ui` and no editor type — so every selection rule can be
//! checked headlessly. `main.rs` owns the pointer gesture and calls into these rules.

use std::collections::BTreeSet;

use egui::{Pos2, Rect};

use crate::entities::Entity;

/// How far the pointer must travel from the press before a press on empty canvas is a
/// selection box rather than a click.
pub const BOX_MIN_DRAG: f32 = 4.0;

/// The selected entities, by index into the editor's entity list. Possibly empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection(BTreeSet<usize>);

impl Selection {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn single(idx: usize) -> Self {
        Self(BTreeSet::from([idx]))
    }

    /// Every entity of a level holding `count` of them.
    pub fn all(count: usize) -> Self {
        Self((0..count).collect())
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn contains(&self, idx: usize) -> bool {
        self.0.contains(&idx)
    }

    /// The selected entity when exactly one is selected.
    pub fn only(&self) -> Option<usize> {
        if self.0.len() == 1 {
            self.0.first().copied()
        } else {
            None
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().copied()
    }

    /// Put `idx` in the selection if it is out, take it out if it is in.
    pub fn toggle(&mut self, idx: usize) {
        if !self.0.remove(&idx) {
            self.0.insert(idx);
        }
    }

    pub fn extend(&mut self, indices: impl IntoIterator<Item = usize>) {
        self.0.extend(indices);
    }

    /// Entity `idx` was removed from the list: drop it, and shift the indices above it
    /// down by one so the same entities stay selected.
    pub fn entity_removed(&mut self, idx: usize) {
        self.0 = self
            .0
            .iter()
            .filter(|&&i| i != idx)
            .map(|&i| if i > idx { i - 1 } else { i })
            .collect();
    }

    /// A Select-tool click on `target` (the top-most entity under the cursor, if any).
    /// `additive` is Shift or ⌘/Ctrl held. Returns whether the click grabs the selection
    /// for dragging.
    pub fn click(&mut self, target: Option<usize>, additive: bool) -> bool {
        match (target, additive) {
            (Some(idx), true) => {
                self.toggle(idx);
                false
            }
            (Some(idx), false) => {
                // A plain click on part of the selection keeps it, so the whole group can
                // be dragged; on anything else it starts over with that entity.
                if !self.contains(idx) {
                    *self = Self::single(idx);
                }
                true
            }
            (None, true) => false,
            (None, false) => {
                self.clear();
                false
            }
        }
    }

    /// A finished selection box hit `hits`: a plain box replaces the selection, one
    /// started with Shift or ⌘/Ctrl held adds to it.
    pub fn apply_box(&mut self, hits: impl IntoIterator<Item = usize>, additive: bool) {
        if !additive {
            self.clear();
        }
        self.extend(hits);
    }
}

/// True once the pointer has moved far enough from the press to be drawing a box.
pub fn is_box_drag(origin: Pos2, current: Pos2) -> bool {
    origin.distance(current) >= BOX_MIN_DRAG
}

/// Whether this frame's keys ask for Select All: ⌘A (Ctrl+A off macOS) while editing
/// (not playing, no modal dialog) and no text field owns the keyboard.
pub fn select_all_requested(command: bool, a_pressed: bool, editing: bool, text_has_focus: bool) -> bool {
    command && a_pressed && editing && !text_has_focus
}

/// Every entity whose bounds intersect `rect` (world space), in list order.
pub fn box_hits(entities: &[Entity], rect: Rect) -> Vec<usize> {
    entities
        .iter()
        .enumerate()
        .filter(|(_, e)| e.bounds().intersects(rect))
        .map(|(idx, _)| idx)
        .collect()
}

/// A selection box in progress, in world space so it stays put while the view scrolls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SelectionBox {
    pub origin: Pos2,
    pub current: Pos2,
    /// Shift or ⌘/Ctrl was held at the press: the box adds to the selection.
    pub additive: bool,
}

impl SelectionBox {
    pub fn new(origin: Pos2, additive: bool) -> Self {
        Self { origin, current: origin, additive }
    }

    pub fn rect(&self) -> Rect {
        Rect::from_two_pos(self.origin, self.current)
    }

    /// Whether the pointer has moved far enough for this to be a box, not a click.
    pub fn is_drag(&self) -> bool {
        is_box_drag(self.origin, self.current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sel(indices: &[usize]) -> Selection {
        let mut s = Selection::new();
        s.extend(indices.iter().copied());
        s
    }

    fn items(s: &Selection) -> Vec<usize> {
        s.iter().collect()
    }

    #[test]
    fn shift_click_toggles_one_entity_in_and_out_without_grabbing() {
        let mut s = Selection::single(0);
        assert!(!s.click(Some(1), true), "a modifier click never starts a drag");
        assert_eq!(items(&s), vec![0, 1], "coin 2 added");
        assert!(!s.click(Some(0), true));
        assert_eq!(items(&s), vec![1], "coin 1 taken out again");
    }

    #[test]
    fn a_plain_click_on_an_unselected_entity_selects_only_it_and_grabs_it() {
        let mut s = sel(&[0, 1]);
        assert!(s.click(Some(2), false));
        assert_eq!(items(&s), vec![2]);
    }

    #[test]
    fn a_plain_click_on_part_of_the_selection_keeps_the_whole_group() {
        let mut s = sel(&[0, 1, 3]);
        assert!(s.click(Some(1), false), "grabbed for a group drag");
        assert_eq!(items(&s), vec![0, 1, 3]);
    }

    #[test]
    fn a_plain_click_on_empty_canvas_clears_and_a_modifier_one_keeps() {
        let mut s = sel(&[0, 1]);
        assert!(!s.click(None, true));
        assert_eq!(items(&s), vec![0, 1], "Shift/⌘ on empty canvas changes nothing");
        assert!(!s.click(None, false));
        assert!(s.is_empty(), "a plain click on empty canvas deselects");
    }

    #[test]
    fn a_plain_box_replaces_and_a_modifier_box_adds() {
        let mut s = sel(&[0]);
        s.apply_box([2, 3], false);
        assert_eq!(items(&s), vec![2, 3]);
        s.apply_box([0], true);
        assert_eq!(items(&s), vec![0, 2, 3]);
    }

    #[test]
    fn select_all_covers_every_entity_and_only_names_one_when_there_is_one() {
        assert_eq!(items(&Selection::all(4)), vec![0, 1, 2, 3]);
        assert!(Selection::all(0).is_empty());
        assert_eq!(Selection::single(5).only(), Some(5));
        assert_eq!(sel(&[1, 2]).only(), None, "two selected is not a single entity");
        assert_eq!(Selection::new().only(), None);
    }

    #[test]
    fn removing_an_entity_keeps_the_same_others_selected() {
        let mut s = sel(&[0, 2, 4]);
        s.entity_removed(2);
        assert_eq!(items(&s), vec![0, 3], "2 dropped, 4 shifted down to 3");
        s.entity_removed(1);
        assert_eq!(items(&s), vec![0, 2], "an unselected removal below still shifts");
        s.entity_removed(5);
        assert_eq!(items(&s), vec![0, 2], "a removal above changes nothing");
    }

    #[test]
    fn a_box_only_counts_once_the_pointer_has_moved_four_pixels() {
        let mut b = SelectionBox::new(Pos2::new(10.0, 10.0), false);
        assert!(!b.is_drag());
        b.current = Pos2::new(13.0, 10.0);
        assert!(!b.is_drag(), "3 px is still a click");
        b.current = Pos2::new(14.0, 10.0);
        assert!(b.is_drag(), "4 px is a box");
        b.current = Pos2::new(0.0, 0.0);
        assert_eq!(b.rect(), Rect::from_min_max(Pos2::ZERO, Pos2::new(10.0, 10.0)), "dragging up-left works too");
    }

    #[test]
    fn select_all_needs_the_command_key_and_an_idle_keyboard() {
        assert!(select_all_requested(true, true, true, false));
        assert!(!select_all_requested(false, true, true, false), "a bare A is not Select All");
        assert!(!select_all_requested(true, false, true, false), "⌘ alone is not Select All");
        assert!(!select_all_requested(true, true, false, false), "inert while playing or in a dialog");
        assert!(!select_all_requested(true, true, true, true), "a focused text field keeps ⌘A for its text");
    }

    fn wall(x: f32, y: f32) -> Entity {
        Entity::new_polygon_with_type_and_color(
            vec![Pos2::new(x, y), Pos2::new(x + 50.0, y), Pos2::new(x + 50.0, y + 20.0), Pos2::new(x, y + 20.0)],
            "wall_tool".to_string(),
            None,
        )
    }

    #[test]
    fn a_box_hits_every_kind_of_entity_it_touches_and_nothing_else() {
        let entities = vec![
            wall(0.0, 0.0),                                                      // 0: inside
            wall(90.0, 0.0),                                                     // 1: partly inside
            Entity::new_rope(Pos2::new(60.0, -100.0), 300.0),                    // 2: passes through
            Entity::new_bitmap(Pos2::new(70.0, 10.0), "coin_tool".to_string(), None), // 3: inside
            wall(500.0, 500.0),                                                  // 4: far away
            Entity::new_rope(Pos2::new(200.0, 0.0), 100.0),                      // 5: right of the box
        ];
        let rect = Rect::from_min_max(Pos2::new(-10.0, -10.0), Pos2::new(100.0, 40.0));
        assert_eq!(box_hits(&entities, rect), vec![0, 1, 2, 3]);
    }

    #[test]
    fn a_rope_is_hit_by_its_thickness_not_just_its_centre_line() {
        let entities = vec![Entity::new_rope(Pos2::new(100.0, 0.0), 200.0)];
        // A box ending 2 px left of the rope's centre line still touches the 6 px rope.
        let touching = Rect::from_min_max(Pos2::new(0.0, 50.0), Pos2::new(98.0, 60.0));
        assert_eq!(box_hits(&entities, touching), vec![0]);
        let clear = Rect::from_min_max(Pos2::new(0.0, 50.0), Pos2::new(90.0, 60.0));
        assert!(box_hits(&entities, clear).is_empty());
    }
}
