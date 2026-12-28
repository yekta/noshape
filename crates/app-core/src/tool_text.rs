//! The tool descriptions: the expanded toolbar tooltip and the tool search's
//! description pane, keyed by the tool's title as the search lists it.
//! Written by us (never Onshape's texts, docs/DESIGN.md "Words"): one to three
//! short sentences that say what the tool makes and what it needs. Their
//! translations are `assets/i18n/own-<code>.tsv`. Drawings have none (their
//! toolbar tooltips are titles only).

/// Part Studio tools (features, sheet metal, frames, PCB), by title.
pub const PART_STUDIO: &[(&str, &str)] = &[
    ("3D fit spline", "Draw a smooth 3D curve through points, or along edges that run smoothly into each other. You can set its direction and curvature at both ends."),
    ("Bend", "Bend a sheet metal part along a line."),
    ("Bend relief", "Change the shape and size of the cutout at the end of one bend."),
    ("Body draft", "Taper a whole part so it comes out of a mold. Select its edges, its faces or the part itself."),
    ("Boolean", "Join parts or surfaces, cut one from another, or keep only where they overlap."),
    ("Boundary surface", "Make a surface that follows the curves around its edges."),
    ("Bridging curve", "Connect two points with a smooth curve. You choose how smoothly it joins at each end."),
    ("Chamfer", "Cut a flat bevel along edges. Set it by one distance, two distances, or a distance and an angle."),
    ("Circular pattern", "Repeat parts, faces or features around an axis. You can skip single copies."),
    ("Composite curve", "Join connected edges, sketch lines and curves into one curve."),
    ("Composite part", "Group parts, surfaces, curves, points or meshes so they act as one part. A closed group hides its pieces, an open one keeps them usable."),
    ("Constrained surface", "Fit a smooth surface to points or a mesh, within a tolerance you set."),
    ("Corner", "Change the shape and size of the cutout at one sheet metal corner."),
    ("Corner break", "Round or bevel the corners of a sheet metal part. Best done last, after all flanges and joints."),
    ("Curve pattern", "Repeat parts, faces or features along a curve. You can skip single copies."),
    ("Cut list", "List the frame segments with their lengths and properties in a table. You can change the properties of any segment."),
    ("Decal", "Place an image on a flat or cylindrical face, with the position, size and angle you want."),
    ("Delete face", "Remove faces from a part. The gap can be healed, capped or left open. Handy for imported parts."),
    ("Delete part", "Delete parts or surfaces. A composite part can also be split back into its pieces."),
    ("Derived", "Reuse geometry from another Part Studio: parts, surfaces, sketches, curves, planes or mate connectors. It updates when the original changes."),
    ("Draft", "Tilt faces by an angle, measured from a plane or a parting line, so the part comes out of a mold."),
    ("Edit curve", "Reshape a curve: simplify it, move its control points, raise its degree or flatten it onto a plane."),
    ("Enclose", "Fill the space closed off by faces, surfaces and parts to make a solid."),
    ("End cap", "Close the open ends of frame segments with a plate, inside or outside the tube. Set its thickness, size and corners."),
    ("External thread", "Cut a standard thread into a cylinder, starting from the edge you select. You can add a chamfer or an undercut."),
    ("Extrude", "Pull a sketch or a flat face straight out to add or remove material. Lines and curves make surfaces or thin walls."),
    ("Face blend", "Round the space between two sets of faces, even where they share no edge."),
    ("Fill", "Close a gap with a surface. Select the edges or curves around it and how smoothly the surface meets each one."),
    ("Fillet", "Round the edges of a part. The radius can stay the same or change along the edge, and a full round replaces a whole face."),
    ("Finish flex PCB model", "Finish the flexible PCB so you can go on with other features. You can also show it unfolded."),
    ("Finish sheet metal model", "Finish the sheet metal so you can go on with other features. What you add afterwards doesn't show in the flat pattern or the table."),
    ("Flange", "Add a wall with a bend along each sheet metal edge you select."),
    ("Flex PCB model", "Make a flexible PCB from a part, a sketch or faces. Its flat pattern and its list of bends stay up to date."),
    ("Form", "Stamp a shape from the library, such as a louver or a dimple, into sheet metal."),
    ("Frame", "Build a frame by running a profile, such as a tube or a beam, along lines and edges. Choose how the corners join and where the ends are trimmed."),
    ("Frame trim", "Trim frame segments where they meet. Earlier groups cut the later ones, or a face cuts them all and the longest piece stays."),
    ("Gusset", "Add corner plates that strengthen the joint between two frame segments. Select the edge where they meet."),
    ("Helix", "Draw a spiral curve around a cylinder, a cone, an axis or a circle. Set its pitch and number of turns."),
    ("Hem", "Fold over the edge of a sheet metal part to make it stiffer and safe to touch."),
    ("Hole", "Make plain, countersunk or counterbored holes at sketch points or mate connectors, in standard screw sizes or your own."),
    ("Intersection curve", "Draw a curve where surfaces or faces cross."),
    ("Isocline", "Draw curves on a face where it has a set angle to a direction, or split the face there. Useful for checking draft."),
    ("Isoparametric curve", "Draw curves that follow the natural lines of a surface, evenly spaced or at the places you choose."),
    ("Jog", "Step a sheet metal wall to the side with two opposite bends along a line."),
    ("Linear pattern", "Repeat parts, faces or features in one or two straight directions. You can skip single copies."),
    ("Loft", "Make a smooth shape between two or more profiles. It can add material, remove it or be a surface."),
    ("Make joint", "Turn the edge between two sheet metal walls into a bend or an open seam."),
    ("Mate connector", "Add a point with a direction to a part or surface. Assemblies use it to line parts up."),
    ("Mirror", "Copy parts, faces or features to the other side of a plane."),
    ("Modify fillet", "Change the radius of rounded edges, or remove the rounding. Handy for imported parts."),
    ("Move boundary", "Make a surface longer or shorter at its edges."),
    ("Move face", "Move, turn or offset faces of a part. Handy for imported parts."),
    ("Mutual trim", "Trim two crossing surfaces against each other. You can merge them into one."),
    ("Offset curve", "Make a curve at a set distance from edges, along the faces next to them. It can also split those faces."),
    ("Offset surface", "Copy a face or surface at a set distance. A distance of 0 makes an exact copy."),
    ("Plane", "Add a plane to sketch on or measure from, placed by the geometry you select."),
    ("Projected curve", "Project a curve onto faces, or make the 3D curve that matches two sketches seen from different sides."),
    ("Query variable", "Give a selection a name so other features in this Part Studio can use it."),
    ("Replace face", "Make a face take the shape of another surface. The part grows or shrinks to meet it. Handy for imported parts."),
    ("Revolve", "Spin a sketch or a flat face around an axis to add or remove material. Lines and curves make surfaces or thin walls."),
    ("Rib", "Turn sketch lines into thin walls that strengthen a part. They reach out until they meet it."),
    ("Routing curve", "Draw a path through points in space for a pipe, wire or hose. Its corners can be rounded, and the points can come from a CSV file."),
    ("Ruled surface", "Make a straight-sided surface that leaves an edge or curve at the angle and length you set."),
    ("Sheet metal loft", "Make a sheet metal part that changes smoothly from one profile to another. Closed shapes get a seam so they can be unfolded."),
    ("Sheet metal model", "Make a sheet metal part from a solid part, a sketch or faces. Its flat pattern and its list of bends stay up to date."),
    ("Shell", "Hollow out a part. Select the faces to open and set the wall thickness."),
    ("Sketch", "Draw in 2D on a plane, a flat face or a mate connector. Most parts start with a sketch."),
    ("Split", "Cut a part, surface or face into pieces with a plane, face, surface or curve."),
    ("Sweep", "Move a profile along a path to add or remove material. The profile can twist or change size on the way."),
    ("Tab", "Add a flat tab to a sheet metal wall, or join two walls with one."),
    ("Tag", "Mark a part as a frame profile, a form tool, a PCB hole or standard content, and give it properties."),
    ("Thicken", "Give a surface or a face thickness to make it solid."),
    ("Transform", "Move, turn, copy or scale parts."),
    ("Trim curve", "Shorten or extend a curve by a distance, or up to other geometry."),
    ("Variable", "Give a value a name. Type # and the name in any number field to use it."),
    ("Wrap", "Wrap a sketch or a face around a cylinder or cone. It can add or remove material, make a surface or split the face."),
];

/// Sketch tools, by title.
pub const SKETCH: &[(&str, &str)] = &[
    ("3 point arc", "Click both ends of the arc, then a point it passes through."),
    ("3 point circle", "Draw a circle through three points."),
    ("Aligned rectangle", "Draw one side at any angle, then set how wide the rectangle is."),
    ("Bezier", "Draw a smooth curve shaped by control points around it. Drag a point to change the curve."),
    ("Center point arc", "Click the center of the arc, then its start and its end."),
    ("Center point circle", "Click the center of the circle, then a point on it."),
    ("Center point rectangle", "Click the center of the rectangle, then a corner."),
    ("Chamfer", "Cut off the corner between two lines. Select the lines or the corner point."),
    ("Circular pattern", "Repeat sketch geometry around a point. Set the angle and the number of copies."),
    ("Circumscribed polygon", "Draw a polygon whose sides touch the outside of a circle."),
    ("Coincident", "Bring points and curves together so they touch."),
    ("Concentric", "Give circles and arcs the same center, or put a point at the center."),
    ("Conic", "Draw an elliptic, parabolic or hyperbolic curve from two ends and a control point. The rho value sets how sharp it is."),
    ("Construction", "Draw helper lines, or turn existing lines into them. They guide the sketch but don't become part of the shape."),
    ("Corner rectangle", "Click one corner of the rectangle, then the opposite one."),
    ("Curvature", "Join a spline or conic to its neighbor so the curve bends equally on both sides."),
    ("Flow", "Join a spline or conic to its neighbor with the smoothest transition. The curvature also changes at the same rate on both sides."),
    ("Dimension", "Set a length, distance, angle or radius."),
    ("Ellipse", "Click the center of the ellipse, then set its length and its width."),
    ("Elliptical arc", "Draw part of an ellipse. Set its center, length and width, then where the arc starts and ends."),
    ("Equal", "Make lines the same length, or circles and arcs the same radius."),
    ("Extend", "Lengthen a line or curve until it meets the next one. If there is none, it ends where you let go."),
    ("Extrude", "Pull a sketch or a flat face straight out to add or remove material. Lines and curves make surfaces or thin walls."),
    ("Fillet", "Round the corner between two lines or curves. Select them or their corner point, then set the radius."),
    ("Fix", "Lock sketch geometry in place."),
    ("Horizontal", "Make lines horizontal, or line points up horizontally."),
    ("Inscribed polygon", "Draw a polygon whose corners lie on a circle."),
    ("Insert DXF or DWG", "Add the drawing in a DXF or DWG file to this sketch."),
    ("Insert image", "Put an image in the sketch to draw over."),
    ("Intersection", "Add the line where a face or surface crosses the sketch plane."),
    ("Line", "Draw a line, or several connected lines."),
    ("Linear pattern", "Repeat sketch geometry in one or two straight directions. Set the distance and the number of copies."),
    ("Midpoint", "Put a point in the middle of a line or arc."),
    ("Midpoint line", "Draw a line from its middle outward to both sides."),
    ("Mirror", "Copy sketch geometry to the other side of a line or plane."),
    ("Normal", "Make a curve meet a line or plane at a right angle."),
    ("Offset", "Copy lines and curves at a set distance from the originals."),
    ("Parallel", "Make lines parallel."),
    ("Perpendicular", "Make two lines meet at a right angle."),
    ("Pierce", "Put a point where a curve from outside the sketch passes through the sketch plane."),
    ("Point", "Add a point."),
    ("Revolve", "Spin a sketch or a flat face around an axis to add or remove material. Lines and curves make surfaces or thin walls."),
    ("Slot", "Draw a slot around connected lines and curves."),
    ("Spline", "Draw a smooth curve through the points you click. Drag a point to change the curve."),
    ("Spline control point", "Click a spline or a Bezier's control lines to add another point to shape it with."),
    ("Split", "Cut a curve into pieces. An open curve needs one point, a closed one needs two."),
    ("Symmetric", "Make two points, lines or curves mirror each other across a line or plane."),
    ("Tangent", "Make two curves, or a curve and a plane, touch smoothly."),
    ("Tangent arc", "Draw an arc that continues smoothly from the end of a line or arc."),
    ("Text", "Drag a box and type. You can choose the font and style."),
    ("Transform", "Move, turn or scale sketch geometry with handles."),
    ("Trim", "Remove the piece of a line or curve you click, up to where it meets others. If it meets none, all of it goes."),
    ("Use", "Copy the edges of a part, face or other sketch into this sketch. They stay linked to the original."),
    ("Vertical", "Make lines vertical, or line points up vertically."),
];

/// Assembly tools, by title.
pub const ASSEMBLY: &[(&str, &str)] = &[
    ("Assembly circular pattern", "Repeat parts or subassemblies around an axis. Set the angle and the number of copies."),
    ("Assembly linear pattern", "Repeat parts or subassemblies in up to three straight directions. Set the distance and the number of copies."),
    ("Assembly mirror", "Add mirrored copies of parts or subassemblies across a plane. You choose how each one is mirrored."),
    ("Ball mate", "Let a part turn freely in every direction around one point. The first part you select moves, the second stays."),
    ("Create Part Studio in context", "Design a new part inside this assembly, with the parts around it as a reference."),
    ("Cylindrical mate", "Let a part turn around an axis and slide along it. The first part you select moves, the second stays."),
    ("Display states", "Save which parts, subassemblies and mates are shown or hidden, and switch between these views by name."),
    ("Fastened mate", "Fix two parts together so they can't move against each other."),
    ("Gear relation", "Link two turning mates like gears: when one turns, the other turns at a set ratio."),
    ("Group", "Lock parts together so they move as one."),
    ("Insert", "Add parts, assemblies, sketches or surfaces from this document or another one, or standard parts such as screws."),
    ("Linear relation", "Link two sliding mates: when one slides, the other slides at a set ratio."),
    ("Mate connector", "Add a point with a direction to a part, surface or sketch. Mates use it to line parts up."),
    ("Parallel mate", "Keep two parts parallel. They can still slide in any direction and turn while parallel."),
    ("Pin slot mate", "Let a pin turn and slide along a slot. Select the pin first, then the slot."),
    ("Planar mate", "Keep a part flat on a plane, where it can slide and turn. The first part you select moves, the second stays."),
    ("Rack and pinion relation", "Link a turning mate to a sliding one, like a gear that rolls along a rack."),
    ("Replace instance", "Swap parts or subassemblies in this assembly for another one."),
    ("Replicate", "Copy a mated part, such as a screw, to every other place with the same geometry."),
    ("Revolute mate", "Let a part turn around an axis, like a hinge. The first part you select moves, the second stays."),
    ("Screw relation", "Make a cylindrical mate move like a screw: turning it also slides it."),
    ("Show mates mode", "Hover over a part or select it to see its mates."),
    ("Slider mate", "Let a part slide along one axis without turning. The first part you select moves, the second stays."),
    ("Snap mode", "Drag a part onto another one to join them. They snap together at their mate connectors with the mate type you choose."),
    ("Tangent mate", "Keep two parts touching at the faces, edges or points you select."),
    ("Update all references to latest versions", "Update every linked part to its latest version or revision. Pinned ones stay as they are."),
    ("Width mate", "Center a part between two faces, such as a tab in a slot. Select the part's two faces first, then the slot's."),
];

/// A description as paragraphs and numbered list items: `(None, text)` or
/// `(Some(n), text)` (`<br>` breaks paragraphs, each `<ol>` numbers its
/// `<li>` items from 1).
pub fn blocks(text: &str) -> Vec<(Option<usize>, String)> {
    let mut out: Vec<(Option<usize>, String)> = Vec::new();
    let mut n = 0;
    let mut rest = text;
    let mut push = |item: Option<usize>, s: &str| {
        let s = s.trim();
        if !s.is_empty() {
            out.push((item, s.to_string()));
        }
    };
    while !rest.is_empty() {
        let next = ["<br>", "<ol>", "</ol>", "<li>"].iter().filter_map(|t| rest.find(t).map(|i| (i, *t))).min();
        let Some((i, tag)) = next else {
            push(None, rest);
            break;
        };
        push(None, &rest[..i]);
        rest = &rest[i + tag.len()..];
        match tag {
            "<ol>" => n = 0,
            "<li>" => {
                let end = rest.find("</li>").unwrap_or(rest.len());
                n += 1;
                push(Some(n), &rest[..end]);
                rest = rest.get(end + "</li>".len()..).unwrap_or("");
            }
            _ => {}
        }
    }
    out
}

fn find(table: &'static [(&'static str, &'static str)], title: &str) -> Option<&'static str> {
    table.iter().find(|(t, _)| *t == title).map(|(_, d)| *d)
}

/// The description of a Part Studio feature tool by feature type id (its
/// registry name is the live title).
pub fn description(id: &str) -> Option<&'static str> {
    find(PART_STUDIO, noshape_model::features::get(id)?.name)
}

/// The description of a sketch toolbar tool by its tooltip title ("Line",
/// "Corner rectangle"; a few of our titles carry Onshape's longer label).
pub fn sketch_description(name: &str) -> Option<&'static str> {
    let title = match name {
        "Use (Project/Convert)" => "Use",
        "Sketch fillet" => "Fillet",
        "Sketch chamfer" => "Chamfer",
        n => n,
    };
    find(SKETCH, title)
}

/// The description of an assembly tool by its title.
pub fn assembly_description(title: &str) -> Option<&'static str> {
    find(ASSEMBLY, title)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every live Part Studio title is a feature of ours, so its tooltip and
    /// search pane show its text.
    #[test]
    fn every_part_studio_text_reaches_its_feature() {
        for (title, text) in PART_STUDIO {
            let ty = noshape_model::features::all().find(|f| f.name == *title).unwrap_or_else(|| panic!("no feature titled {title}"));
            assert_eq!(description(ty.id), Some(*text), "{title}");
        }
    }

    const TABLES: [(&str, &[(&str, &str)]); 3] = [("partStudio", PART_STUDIO), ("sketch", SKETCH), ("assembly", ASSEMBLY)];

    /// The tools are live's, the words our own (checked against the capture
    /// of live's texts when it is on this machine).
    #[test]
    fn live_s_tools_in_our_own_words() {
        let Ok(raw) = std::fs::read_to_string("/root/onshape-research/live/dom/ui-e-tool-descriptions-live.json") else { return };
        let live: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let words = |s: &str| s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect::<Vec<_>>();
        // Tools added after the capture (10-22): Flow (live 1716).
        let newer = ["Flow"];
        for (group, table) in TABLES {
            let map = live[group].as_object().unwrap();
            assert_eq!(map.len(), table.iter().filter(|(t, _)| !newer.contains(t)).count(), "{group}");
            for (title, text) in table.iter().filter(|(t, _)| !newer.contains(t)) {
                let (theirs, ours) = (words(map[*title].as_str().unwrap()), words(text));
                assert_ne!(ours, theirs, "{group} {title}");
                let run = theirs.windows(7).find(|w| ours.windows(7).any(|o| o == *w));
                assert_eq!(run, None, "{group} {title}: seven words in a row are Onshape's");
            }
        }
    }

    /// Short enough to read at a glance, and translated in every language.
    #[test]
    fn descriptions_are_short_and_translated() {
        for (group, table) in TABLES {
            for (title, text) in table {
                assert!(text.len() <= 150 && text.ends_with('.') && !text.contains('<'), "{group} {title}: {text}");
                for (code, _) in crate::i18n::LANGUAGES.iter().filter(|(c, _)| *c != crate::i18n::DEFAULT) {
                    assert!(crate::i18n::translated(*code, text), "{code}: {group} {title}");
                }
            }
        }
    }

    /// A custom feature's own description may hold a list.
    #[test]
    fn lists_become_numbered_items() {
        let list = blocks("Make a frame:<br><ol><li>Select the profile.</li><li>Select the path.</li></ol>");
        assert_eq!(list, vec![(None, "Make a frame:".to_string()), (Some(1), "Select the profile.".to_string()), (Some(2), "Select the path.".to_string())]);
        assert_eq!(blocks("Plain text."), vec![(None, "Plain text.".to_string())]);
    }

    #[test]
    fn sketch_titles_with_our_longer_labels() {
        assert_eq!(sketch_description("Use (Project/Convert)"), find(SKETCH, "Use"));
        assert!(sketch_description("Line").is_some());
    }
}
