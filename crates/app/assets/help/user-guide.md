# Noshape help

Noshape works the way Onshape does, on your computer and offline: every menu, dialog and shortcut is where Onshape has it. This guide covers what is particular to a local app and where to start.

## Documents

- A document is one **.noshape** file. It holds its tabs, its whole history, its versions and its workspaces.
- New documents go in your documents folder (**Documents/noshape**). The documents page's footer shows the folder; click it to open it in your file manager.
- **Create ▾ › Document…** makes a document with Part Studio 1 and Assembly 1. **Create ▾ › Folder…** makes a folder on disk.
- Right-click a document for Open, Rename, Copy workspace…, Details, Versions and history, Labels…, Move to…, Send to trash, and **Show in Explorer** (Windows), **Show in Finder** (Mac) or **Show in folder** (Linux).
- Edits are saved as you make them. There is no Save command.

### Document notes

The left rail's **Document notes** holds notes for the whole document, written in Markdown. Everyone who opens the file sees them; they are kept with the document's history.

### Performance

The left rail's **Performance** panel shows how long each tab takes to regenerate and to draw; its stopwatch shows every feature's regeneration time in the feature list, to find the feature that makes a Part Studio slow.

## Tabs

- The tab bar's **+** adds Part Studios, Assemblies, Drawings, Variable Studios, Feature Studios, Material Libraries and folders, or imports a file.
- Right-click a tab to rename, duplicate, copy, export or delete it. Drag a tab to reorder it, or onto a folder to file it.
- **Ctrl+Space** (hold) switches between recent tabs; **Alt+T** opens the Tabs panel.

The Tabs panel (**Alt+T**) lists every tab and folder: search them, sort them, filter them by kind, and right-click one for its menu. Select several with Ctrl+click to file or move them together.

## Modeling

- **Part Studio:** sketches and features build parts; the feature list on the left is the order they regenerate in. Roll back with the rollback bar, edit a feature by double-clicking it.
- **Assembly:** insert parts and subassemblies (**i**), then mate them. Instances can come from this document or from a version of another document.
- **Drawing:** Create Drawing… from a Part Studio or an Assembly, then add views, dimensions, notes and tables. Export as PDF, DXF or DWG from the tab's menu.
- **Variable Studio:** variables (#name) any Part Studio or Assembly can use; tick Insert into all Part Studios and Assemblies, or insert it where needed.
- **Feature Studio:** your own features in FeatureScript. Commit (**Ctrl+S**, **⌘S** on a Mac) to use them; Help › FeatureScript documentation opens the standard library's source.

### Variable Studios

- A Variable Studio is a table of variables (#name) shared between tabs. **Insert into all Part Studios and Assemblies** puts it in every one of them; otherwise insert it where it's needed with the Variable table's **Insert Variable Studio**.
- Values can be expressions (`#width * 2`); a variable inserted from another studio can be used in this one.
- Renaming a variable renames it in every tab that uses the studio. A Variable Studio can be configured (the Configuration panel on the right), and inserted in a chosen configuration.

### Variable tables

A Part Studio's or Assembly's **Variable table** (right strip) lists its own variables and those of the Variable Studios it uses, inserted ones first. A variable defined twice takes the last value; the earlier row says it is overwritten.

### Configurations

The **Configuration panel** (right strip) adds inputs (lists, checkboxes, variables and text) to a Part Studio, Assembly or Variable Studio. Right-click a feature's value to configure it; each row of the table is one configuration. Visibility conditions show an input only when others have given values.

### Custom tables

**Custom tables** (right strip) are tables a Feature Studio defines for a Part Studio: a parts list, a measurement summary, or anything else its FeatureScript computes. Pick one from the panel's table selector.

### Hole table

The **Hole table** panel (right strip) lists the holes of each part: a row for each size, with its tag, drill angle and quantity. It shows when the Part Studio has a Hole feature.

### Cut list

The **Cut list** panel (right strip) lists frame members: a row for equal ones, with their quantity, length and end angles. Each Cut list feature has a table of its own.

### Inspection data

The Part Studio's **Inspection** panel (right strip) lists the tolerances given to sketch dimensions and feature parameters, and the annotations and dimensions added with its tools, for any part of the Part Studio.

### Custom features

Features from a Feature Studio, in this document or another one's version, are added to the toolbar with **Add custom features**. Commit the Feature Studio for its features to update.

### Custom materials

A **Material Library** tab holds your own materials (density and properties); add it in Preferences › Material libraries to use its materials in every document.

### Exploded views

In an Assembly, **Exploded views** (right strip) move instances away from their mated positions step by step, to show how the parts fit together. The assembly itself is unchanged.

### Named positions

In an Assembly, **Named positions** (right strip) keep positional variations of the assembly: the values of its driving mates and the positions of its subassemblies, each under a name. Apply one to put the assembly in that position.

### Sketch tools

Press a tool's key or its toolbar button; the key again, or Esc, goes back to selecting. **F1** in a sketch opens this guide at the tool that is on, or the last one used.

#### Line

**L**. Click a start and an end point; each click after that draws the next line from the last end. Drag from a point for a single line. Esc or a double-click ends the chain.

#### Midpoint line

Click the line's midpoint, then one end.

#### Corner rectangle

**G**. Click two opposite corners.

#### Center rectangle

**R**. Click the centre, then a corner.

#### Aligned rectangle

Click two corners along one side, then a point on the opposite side.

#### Center point circle

**C**. Click the centre, then a point on the circle.

#### 3 point circle

Click three points on the circle.

#### 3 point arc

**A**. Click both ends, then a point the arc passes through.

#### Tangent arc

Click the end of a line or arc, then the arc's other end; the arc is tangent where it starts.

#### Center point arc

Click the centre, the start and the end.

#### Elliptical arc

Click the centre, the end of the major axis, a point for the minor radius, then the start and the end.

#### Point

**Shift+S**. Click to place a point.

#### Spline

Click the points the curve passes through; double-click the last one, or click the first to close it.

#### Bezier

Click the curve's control points.

#### Spline control point

Click a point on a spline to add a control point there.

#### Conic

Click both ends, the point the end tangents meet at, then a point the curve passes through.

#### Slot

Click the centre line's points, then a point for the width. Esc discards a slot not yet finished.

#### Inscribed polygon

Click the centre, then a corner. The number of sides can be typed while drawing.

#### Circumscribed polygon

Click the centre, then the middle of a side.

#### Ellipse

Click the centre, the end of the major axis, then a point for the minor radius.

#### Text

Click to place a text box, then type the text.

#### Sketch fillet

**Shift+F**. Click a corner, or drag from it, to round it. The radius stays for the next fillet; type a value to change it.

#### Sketch chamfer

Click a corner, or drag from it, to bevel it. The distances stay for the next chamfer.

#### Trim

**M**. Click a piece of a curve, or drag across several, to cut it back to the nearest intersections.

#### Extend

**X**. Click near a curve's end to extend it to the next curve.

#### Split

Click a curve where it should be cut in two.

#### Offset

**O**. Select curves, then drag or type the distance; Enter makes the offset.

#### Mirror

Select the mirror line, then each curve to mirror.

#### Linear pattern

Select curves, then set the directions, counts and distances. A click on empty space makes the pattern.

#### Circular pattern

Select curves, then the centre, count and angle. A click on empty space makes the pattern.

#### Transform

Select curves, then drag the arrows and rings to move or rotate them.

#### Use / project edges

**U**. Click model edges or faces to project them into the sketch, linked to the model.

#### Intersection

Click faces or parts to add their intersection with the sketch plane, linked to the model.

#### Insert DXF or DWG

Places the curves of a DXF or DWG file in the sketch.

#### Insert image

Places a picture in the sketch, to trace over.

#### Dimension

**D**. Click one or two curves or points, place the dimension, then type its value.

#### Coincident

**I**. The selected points share one place, or a point lies on a curve.

#### Concentric

**Shift+O**. Circles, arcs and ellipses share a centre.

#### Parallel

**B**. The selected lines are parallel.

#### Tangent

**T**. A curve touches another without crossing it.

#### Horizontal

**H**. Lines, or two points, are horizontal.

#### Vertical

**V**. Lines, or two points, are vertical.

#### Midpoint

**Shift+M**. A point stays at the middle of a line or between two points.

#### Perpendicular

**Shift+L**. Two lines meet at a right angle.

#### Equal

**E**. Lines are of equal length, or circles and arcs of equal radius.

#### Symmetric

**Shift+Q**. Two curves or points are mirrored about a line.

#### Fix

**Shift+J**. A curve or point keeps its place.

#### Normal

**Shift+K**. A line is normal to a curve.

#### Pierce

**Shift+G**. A point lies where a model curve crosses the sketch plane.

#### Curvature

**Shift+U**. Two curves meet with the same curvature.

#### Flow

A spline's end flows along a model face's direction.

## Panels and dialogs

The **?** at the foot of a panel or dialog opens this guide at its section.

### Tool search

**Alt+C** opens a search over the tools of the tab you are in. Type part of a name, move with the arrow keys and press Enter to start the tool. With **Highlight tool in toolbar** on, the found tool's button is marked too.

### Measure

Select one or two things (a face, an edge, a point, a part) and the panel shows their size and the distance and angle between them. **Measure type** narrows it to one kind of value; the two unit lists change only what is shown here.

### Mass properties

Select parts to see their mass, volume, surface area, center of mass and inertia. A part needs a material for its mass. **Override**, in an assembly's panel and in a part's properties, lets you type a value in place of the computed one.

### Section view

Select a plane or a flat face to cut the view there, then drag the arrow to move the cut. Only the view is cut; the parts stay whole.

### Surface analysis

Colors, stripes and combs over the parts show how their faces run: stripes that break at an edge mean the faces meet there without a smooth transition, and a comb shows how much a curve bends along its length. Close the panel to see the parts as before.

### Isolate

Shows the selected parts alone and fades or hides the rest. Close the panel to bring everything back.

### Named views

Keeps the way you look at the model now under a name: type the name and press **+**. Pick a name from the list to look at the model that way again.

### Graphics preferences

How the 3D view is drawn: light and shadow, the lines of phantom edges and meshes, and how a sketch looks. They are yours, for every document.

### Appearance

The color and see-through of a part, a face or a feature. A face's own appearance is drawn over its part's.

### Materials

A material gives a part its density, which its mass is computed from. Search the list, or add your own materials in a Material Library tab.

### Select other

Lists everything under the pointer, front to back. Move over a row to see it light up in the view and click the one you want.

### Create selection

Selects many faces or edges at once from one you pick: a pocket, a boss, a hole, its fillets, whatever runs on smoothly from it, or every edge of the same length or radius.

### References

Lists the versions this tab uses, of this document and of others. Update them all to the latest, or choose the rows and their versions under **Selective update**.

### Repair

Shows this Part Studio beside the model as it was at an earlier point of its history, so that you can see what a broken feature used to refer to and select it again. Open it with **View in repair** in the menu of an entry of the history. **Synchronize view** turns both views together.

### Editing in context

Edits a Part Studio while the assembly it stands in is shown around it, so that a sketch or feature can use the other parts. What it uses is kept as it was when the context was made, until you update the context.

### Dynamic suppression

Keeps an instance in the assembly only while an expression holds: type it at **Unsuppressed if**, such as `#length < 20 mm`.

### Inserting instances

Pick a part, Part Studio or assembly from this document or another one, then click in the view to place it. The check mark places it at the origin.

### Mates

A mate holds two instances together at a mate connector on each, and its type says how they can still move. Limits stop a movement at a distance or angle. A group holds several instances as they stand.

### Mate connectors

A mate connector is a point with directions on a part, where mates take hold. Pick where it sits, then flip or turn it.

### Relations

A relation ties two mates' movements together: gears, a rack and its gear, a screw, or two sliders.

### Animate

Moves one mate through the values you give it, once or over and over, to see how the assembly runs.

### Assembly patterns

Repeat instances in a row, around an axis, or in the places of a feature's own pattern. The copies follow the first one's changes.

### Replace instances

Swaps the selected instances for another part or assembly. Mates are kept where the new one has a matching place for them.

### Interference

Select instances to find where they run into each other. Each row is one pair: rest the pointer on it to see the shared volume in the view and its size.

### Bill of materials

Lists the assembly's parts and how many there are of each. Click a cell to edit it, or a column's title for its menu. It can also be put on a drawing.

### Standard content

Bolts, nuts, washers and other standard parts by standard and size. Select holes first and one is fastened in each.

### Drawing properties

The sheet's standard, units, text, lines and arrowheads. Every dimension and note follows them unless it has its own.

### Notes

Text on a drawing sheet, with or without a leader to a view. Its style, size and color can differ within one note.

### Constraint manager

Lists the sketch's constraints and which of them conflict. Rest the pointer on one to see it in the sketch, or click it to select it. **Delete all** removes the selected ones.

### Profile inspector

Lists a sketch's loose ends: the points where its outline is open, so that a region can't be extruded. Click a row, or **Previous** and **Next**, to go from one to the other.

## Versions and workspaces

- **Versions and history** (the clock on the left rail) lists versions, workspaces and every change.
- **Create version…** keeps the current state. Right-click a version to open it, branch a workspace from it, compare, or restore it.
- Right-click another workspace to merge it into the current one.

### Compare

Right-click a version or workspace › **Compare** shows the differences with the current workspace: changed features in the list (> only in the first, < only in the second), the geometry blended with the slider, and each feature's parameters side by side. Assemblies and drawings can't be compared.

### Merging

Right-click another workspace › **Merge into current workspace…** brings its changes in: per tab, keep this workspace's, merge both, or replace with the other's.

### Workspace protection

**Workspace protection** limits a workspace to merges: geometry, drawing and metadata changes and new tabs come only from merging another workspace in, while versions, branching and release management stay allowed.

### Release management

A release gives parts, assemblies and drawings a revision and freezes them in a version. **Company settings › Release management** sets who approves, how part numbers are made and the order of the revisions.

## Import and export

- Import STEP, IGES, Parasolid, STL, DXF, DWG, images and other files from **+ › Import…** or the documents page's **Create ▾ › Import files…**.
- Export parts, Part Studios and Assemblies from a tab's or a part's **Export…**; drawings from the drawing tab's menu.

### Printing

In a Part Studio or an Assembly, **☰ › Print…** opens **Print setup** beside the feature list and draws a dashed frame over the graphics area: what is inside the frame is printed. Pick the **paper** (Letter, Legal, Tabloid, A0–A10, ANSI C–E) and the **orientation**; the frame takes the paper's shape. You can still rotate and zoom the view while the panel is open. **Download image** saves the framed view as a PNG at about 300 dpi, named after the tab; **Print** opens it on a page of that paper for your system's print dialog. The paper and orientation you chose last come back next time. In a drawing, **☰ › Print…** prints the sheets.

## Preferences

On the documents page, **your name ▾ › Preferences…** sets the units of new documents, the language, the theme, mouse controls, keyboard shortcuts, the shortcut toolbars, material libraries and export rules.

### Default units

Preferences › Units sets the units new documents start with. A document's own units are in its ☰ › Workspace units…; changing them shows every value in the new unit.

## Keyboard shortcuts

Press **?** (Shift+/) or use Help › Keyboard shortcuts for the list of the tab you are in. Preferences › Keyboard shortcuts changes them.

## Command line and coding agents

- **Help › Install command line tool…** adds the `noshape` command: everything the app does, from a terminal or a script.
- **Help › Connect to coding agents…** lets an agent (Claude, Codex and others) work on your documents through the same commands.

## When something looks wrong

- **Help › System check** shows your graphics, memory and disk, and whether Noshape runs on your graphics card or in software.
- **Help › About** shows the version.
