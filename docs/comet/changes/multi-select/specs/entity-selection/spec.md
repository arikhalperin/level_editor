# Entity selection

Complete target behaviour of selecting entities in the editor: which entities are selected, how the Select tool, keyboard and Edit menu change that, and what acts on the selection.

## Selection model

- The editor holds a set of selected entities (by index into the entity list), possibly empty. Every selected entity is drawn with the existing selected highlight (green outline / green line / yellow vertices, per kind).
- The selection is not saved with the level. Undo, redo, loading a level, starting a new level and applying a generated level clear it.
- When the Delete tool removes an entity, that entity leaves the selection and the indices of the remaining selected entities are adjusted, so the same entities stay selected.

## Select tool — clicks

- Plain left click on an unselected entity: the selection becomes that entity alone and a drag begins (top-most entity under the cursor wins, as today).
- Plain left click on an entity that is already selected: the selection is unchanged and a drag of the whole selection begins.
- Shift-click, or ⌘-click (Ctrl-click off macOS), on an entity toggles that entity in or out of the selection; no drag begins.
- Plain left click on empty canvas that moves less than 4 px before release clears the selection and leaves polygon edit mode, as today. With Shift/⌘ held it leaves the selection unchanged.
- Double-click on a polygon enters vertex-edit mode for it; the selection becomes that polygon alone. Vertex editing is unchanged.

## Select tool — box selection

- Pressing on empty canvas and dragging at least 4 px draws a selection rectangle from the press point to the cursor (thin outline with a faint fill), in world space so it stays correct while scrolling.
- On release, every entity whose bounds intersect the rectangle is selected: a bitmap's rect, a polygon's vertex bounding box, a rope's segment from anchor to bottom end (with its 6 px thickness). A plain box replaces the selection; a box started with Shift or ⌘ held adds to it.
- A box never starts in polygon edit mode (clicks there keep their vertex-edit meaning) and never starts over the toolbox, a floating window, the menu bar or the minimap.

## Group drag

- Dragging moves every selected entity by the same pointer delta (polygons by all vertices, bitmaps by position, ropes by anchor). Nothing moves until the pointer is 4 px from the press, so a click never nudges an entity; past that the selection catches up and stays under the pointer.
- One drag is one undo step: one ⌘Z after the drag puts every moved entity back. A press and release that moved nothing adds no undo step.
- Starting play ends a Select gesture in progress: a drag that already moved something keeps that move as one undo step, a selection box is dropped without changing the selection, and the release that follows during play changes nothing.

## Select All and the Edit menu

- ⌘A (Ctrl+A off macOS) selects every entity in the level and leaves polygon edit mode. It does not change the current tool or cancel a polygon or rope in progress.
- A new Edit menu sits between File and Level, with **Select All** (showing the ⌘A / Ctrl+A shortcut) and **Deselect All**.
- ⌘A and both menu items are inert while playing or while the level-size dialog is open; ⌘A is also ignored while a text field has keyboard focus. The disabled menu items' hover text names the reason: "Stop play mode first" or "Close the Level Size dialog first".

## Escape

- Escape keeps its priority order: close help, cancel polygon in progress, cancel rope in progress, leave polygon edit mode. When none of those applies, it clears the selection.

## Actions that stay single-entity

- Delete / Backspace only remove the selected vertex of the polygon in edit mode; they never delete entities.
- Level → Blocker Pattern…, Level → Clear Pattern and the Patterns gallery thumbnails are enabled only when exactly one entity is selected and it is a polygon (and play is not running); otherwise disabled with hover text asking for a single polygon.

## Help

- The help window lists Shift/⌘-click toggling, box selection by dragging on empty canvas, group drag, ⌘A / Ctrl+A select all, Escape clearing the selection, and the Edit → Select All / Deselect All items. The Select tool's existing mouse entry is updated to match.

## Acceptance

- A1 — With the Select tool, Shift-click or ⌘/Ctrl-click on an entity toggles it in or out of the selection without moving anything, and every selected entity is drawn highlighted.
- A2 — Dragging on empty canvas draws a visible selection rectangle; on release exactly the entities whose bounds intersect it (bitmaps, polygons and ropes) are selected — replacing the selection, or adding to it when Shift/⌘ was held; a press that moves less than 4 px behaves as a click.
- A3 — ⌘A / Ctrl+A and Edit → Select All select every entity; Edit → Deselect All clears the selection; all are inert while playing or the size dialog is open, and ⌘A is ignored while a text field has focus.
- A4 — Dragging any selected entity moves the whole selection by the same delta (after a 4 px dead zone, so a click never moves anything), and a single undo restores all of them; a plain click on an already-selected entity keeps the multi-selection; starting play mid-gesture keeps a partial move as one undo step and drops a box.
- A5 — Single-entity behaviour is preserved: plain click on an unselected entity selects only it, plain click on empty canvas clears the selection, double-click on a polygon enters edit mode with only it selected, Escape clears the selection when it has nothing else to do, the Delete tool keeps other selected entities selected, and undo/redo clear the selection.
- A6 — Pattern menu items and gallery thumbnails are enabled only when exactly one polygon is selected; Delete/Backspace still only remove a vertex in polygon edit mode.
- A7 — The help window documents Shift/⌘-click, box selection, group drag, ⌘A / Ctrl+A, Escape clearing the selection, and Edit → Select All / Deselect All.
