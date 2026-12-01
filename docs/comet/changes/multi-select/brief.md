# Outcome

The editor's Select tool can hold several entities at once: Shift/⌘-click toggles entities in and out, dragging on empty canvas draws a selection box, and ⌘A (Ctrl+A off macOS) or Edit → Select All selects every entity. Dragging any selected entity moves the whole selection together.

# Scope

- Replace the single `selected_entity` with a set of selected entities, shown with the existing selected highlight.
- Shift-click / ⌘-click (Ctrl-click off macOS) toggling with the Select tool.
- Box (marquee) selection by dragging on empty canvas with the Select tool.
- Select All via ⌘A / Ctrl+A and a new Edit menu with Select All and Deselect All.
- Group drag of the whole selection as one undo step.
- Help window entries for the new inputs and menu.

# Non-goals

- Delete/Backspace removing selected entities (they keep removing only a polygon vertex in edit mode).
- Applying a pattern to several polygons at once.
- Copy/paste, duplicate, align, group/ungroup, or nudging the selection with arrow keys.
- Saving the selection in the level file or keeping it across undo/redo.

# Acceptance examples

- Three coins on the canvas: click coin 1, Shift-click coin 2 → both highlighted; Shift-click coin 1 again → only coin 2 highlighted.
- Drag from empty canvas across two walls and a rope → a rectangle follows the cursor; on release all three are selected and nothing else is.
- Press ⌘A → every entity is highlighted; drag one of them 50 px right → all move 50 px right; one ⌘Z puts them all back.
- With two entities selected, Level → Blocker Pattern… is disabled.

# Constraints and invariants

- Play mode never changes the selection or the level: ⌘A, Edit menu items, box and modifier clicks are inert while playing.
- ⌘A must not be taken while a text field (e.g. the AI generation prompt) has keyboard focus.
- Clicks on the toolbox, floating windows, the menu bar or the minimap are consumed there, as today.
- Existing single-entity behaviour (plain click selects and drags one entity, empty click deselects, double-click enters polygon edit mode) stays the same.

# Decisions

- D1: Multiselect = Shift/⌘-click toggle **and** drag box on empty canvas; the box selects every entity it touches (bounds intersect), not only fully enclosed ones. (user)
- D2: Select All = ⌘A / Ctrl+A **and** a new Edit menu with Select All and Deselect All. (user)
- D3: Only group drag acts on a multi-selection; Delete and patterns stay single-entity. (user)
- D4: Plain click on an entity that is already selected keeps the selection and drags it all; plain click on an unselected entity selects only it. (default)
- D5: A plain box replaces the selection; a box started with Shift or ⌘ held adds to it. A press-and-release that moves less than 4 px is a click, not a box. (default)
- D6: Escape, when it has nothing else to do (help, polygon/rope in progress, edit mode), clears the selection. (default)
- D7: Pattern menu items and gallery thumbnails are enabled only when exactly one polygon is selected. (default, follows D3)
- D8: After verification round 1 the user asked to fix three edge cases: starting play mid-gesture ends it cleanly (partial drag stays one undo step, box dropped), a 4 px dead zone stops a click from nudging an entity, and the Edit menu's disabled hover text names the real reason. (user, 2026-10-01)

# Open questions

- None. Shape confirmed by the user on 2026-10-01.

# Verification expectations

- `cargo build` and `cargo test` pass.
- Unit tests cover selection-set logic: toggle, box hit-testing per entity kind, select all, group translate with a single undo step, index fix-up when the Delete tool removes an entity, pattern availability.
