//! Materials and appearances: list the material libraries, assign a
//! material to parts (density for mass properties), set the appearance of
//! parts, faces or features, remove appearances.

use super::{doc_field, edit_studio, s, strings, studio_target, tab_field};
use crate::appearance::{self as ap, AppearanceEditTarget};
use crate::error::OpError;
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, doc, refs};
use noshape_model::partstudio::TessQuality;
use noshape_model::reference::{BodyId, Reference};
use serde_json::{Value, json};

const TESS: [(&str, TessQuality); 5] = [("auto", TessQuality::Auto), ("coarse", TessQuality::Coarse), ("medium", TessQuality::Medium), ("fine", TessQuality::Fine), ("very_fine", TessQuality::VeryFine)];

pub fn ops() -> Vec<Op> {
    vec![
        Op {
            group: "material",
            verb: "list",
            summary: "List the materials of the material libraries",
            description: "The Material panel's libraries: the Onshape Material Library and the document's Material Library tabs, with each material's category and density (kg/m³).",
            fields: vec![doc_field(), opt("search", s(), "Only materials whose name or category contains this.")],
            mutates: false,
            destructive: false,
            run: list,
        },
        Op {
            group: "material",
            verb: "library_update",
            summary: "Replace a Material Library tab's materials with a CSV file's",
            description: "A Material Library tab's menu › Update…: the CSV (columns Category, Name, Density [kg/m^3], then any extra columns; one material per row) from local file `path`, or its text as `csv`, replaces the library (\"Update material library\"). Its materials are then in material_list and part_set_material. Make the tab with tab_create kind materiallibrary.",
            fields: vec![
                doc_field(),
                req("tab", s(), "Material Library tab, by name or id."),
                opt("path", s(), "Local CSV file."),
                opt("csv", s(), "The CSV text (instead of `path`)."),
            ],
            mutates: true,
            destructive: true,
            run: library_update,
        },
        Op {
            group: "material",
            verb: "library_export",
            summary: "Export a Material Library tab as a CSV file",
            description: "A Material Library tab's menu › Export…: the library as CSV (the columns library_update reads) written to `path`; without `path`, replies with the text.",
            fields: vec![doc_field(), req("tab", s(), "Material Library tab, by name or id."), opt("path", s(), "Where to write the CSV file.")],
            mutates: false,
            destructive: false,
            run: library_export,
        },
        Op {
            group: "part",
            verb: "set_material",
            summary: "Assign a material to parts (density for mass properties)",
            description: "The Material panel: a library material by name (`material_list`), or a custom material with `density`. One edit (\"Assign material\").",
            fields: vec![
                doc_field(),
                tab_field(),
                opt("parts", strings(), "Part ids (`body:…`) or names."),
                opt("part", s(), "One part (instead of `parts`)."),
                opt("material", s(), "Library material name, e.g. \"Aluminum - 6061\"; or the custom material's name with `density`."),
                opt("library", s(), "Library to take it from (default: the first that has it)."),
                opt("density", json!({ "type": "number", "exclusiveMinimum": 0 }), "Custom material: density in kg/m³."),
            ],
            mutates: true,
            destructive: false,
            run: set_material,
        },
        Op {
            group: "part",
            verb: "set_appearance",
            summary: "Set the color and transparency of parts, faces or a feature (the Appearance editor)",
            description: "Give `parts`, `faces`, `feature` or `features`. Color as \"#3b61b4\" or [r, g, b] (0–255, sRGB); transparency 0 (opaque) to 1. Parts also take the tessellation quality. Give one of the three or more: what isn't given stays as it is. One edit (\"Edit appearance\").",
            fields: vec![
                doc_field(),
                tab_field(),
                opt("parts", strings(), "Part ids or names."),
                opt("faces", strings(), "Face ids (`face:…`); also features (`feature:…`), one appearance for them all."),
                opt("feature", s(), "Feature id or name (its faces; a sketch: its curves)."),
                opt("features", strings(), "Several features (ids or names): the feature list's Add appearance to N features… / Edit appearance of N sketches…, one feature appearance each."),
                opt("color", json!({ "type": ["string", "array"] }), "\"#rrggbb\" or [r, g, b] (not given: stays as it is)."),
                opt("transparency", json!({ "type": "number", "minimum": 0, "maximum": 1 }), "0 opaque … 1 invisible (not given: stays as it is)."),
                opt("tessellation", json!({ "type": "string", "enum": TESS.iter().map(|t| t.0).collect::<Vec<_>>() }), "Parts: tessellation quality (not given: stays as it is)."),
            ],
            mutates: true,
            destructive: false,
            run: set_appearance,
        },
        Op {
            group: "part",
            verb: "remove_appearance",
            summary: "Remove custom appearances (Appearance panel › Remove appearance)",
            description: "A part's own appearance (`parts`), or face / feature appearances by index (`appearances`, from part_appearances).",
            fields: vec![doc_field(), tab_field(), opt("parts", strings(), "Part ids or names."), opt("appearances", json!({ "type": "array", "items": { "type": "integer", "minimum": 0 } }), "Face / feature appearance indices.")],
            mutates: true,
            destructive: true,
            run: remove_appearance,
        },
        Op {
            group: "part",
            verb: "appearance_row",
            summary: "Rename, suppress or unsuppress a face appearance (Appearance panel › its row's menu)",
            description: "Face / feature appearance `index` (from part_appearances): `name` renames it (the panel's Rename… dialog), `suppressed` suppresses it (its faces show their part's colour, the row greyed) or brings it back. Edit appearance… is part_set_appearance with the faces, Delete is part_remove_appearance.",
            fields: vec![doc_field(), tab_field(), req("index", json!({ "type": "integer", "minimum": 0 }), "Face / feature appearance index."), opt("name", json!({ "type": "string" }), "New name."), opt("suppressed", json!({ "type": "boolean" }), "Suppress (true) or unsuppress (false).")],
            mutates: true,
            destructive: false,
            run: appearance_row,
        },
        Op {
            group: "part",
            verb: "appearances",
            summary: "The Part Studio's custom appearances and materials (the Appearance panel)",
            description: "Each part's material, density and own appearance, the face / feature appearances with their index, and the face appearances an import made (`imported`: one per face whose file colour differs from its part's, with its `source` feature).",
            fields: vec![doc_field(), tab_field()],
            mutates: false,
            destructive: false,
            run: appearances,
        },
    ]
}

fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

fn tess_name(t: TessQuality) -> Option<&'static str> {
    TESS.iter().find(|x| x.1 == t).map(|x| x.0)
}

fn color_json(c: [f32; 4]) -> Value {
    json!({ "color": hex([ap::lin_to_srgb(c[0]), ap::lin_to_srgb(c[1]), ap::lin_to_srgb(c[2])]), "transparency": ((1.0 - f64::from(c[3])) * 1000.0).round() / 1000.0 })
}

/// Parts by id or by the name the parts list shows.
fn parts_arg(od: &mut crate::OpenDoc, tab: noshape_model::document::TabId, a: &Args, name: &str) -> Result<Vec<BodyId>, OpError> {
    let r = od.regenerate_unmeshed(tab, None)?;
    // `parts`, or one `part`.
    let list: Vec<Value> = match (a.opt_array(name)?, a.opt_str("part")?) {
        (Some(l), _) => l.clone(),
        (None, Some(p)) => vec![json!(p)],
        (None, None) => return Err(OpError::param(name, "the parts (ids or names), or one `part`")),
    };
    let named = r.display.bodies.iter().map(|b| (b.name.clone(), b.id.clone())).collect::<Vec<_>>();
    list.iter()
        .enumerate()
        .map(|(i, v)| {
            let key = v.as_str().ok_or_else(|| OpError::param(&format!("{name}[{i}]"), "a part id or name"))?;
            refs::pick_part(&named, key).map_err(|e| e.with_param(format!("{name}[{i}]")))
        })
        .collect()
}

fn list(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let q = a.opt_str("search")?.map(|s| s.to_lowercase());
    let rows: Vec<Value> = ap::library_materials(od.doc())
        .into_iter()
        .filter(|m| q.as_ref().is_none_or(|q| m.name.to_lowercase().contains(q) || m.category.to_lowercase().contains(q)))
        .map(|m| json!({ "library": m.library, "name": m.name, "category": m.category, "density_kg_m3": (m.density * 1000.0).round() / 1000.0 }))
        .collect();
    Ok(json!({ "materials": rows }).into())
}

fn library_tab(od: &crate::OpenDoc, a: &Args) -> Result<noshape_model::document::TabId, OpError> {
    use noshape_model::document::TabContent;
    doc::tab_of_kind(od.doc(), Some(a.str("tab")?), "Material Library", |c| matches!(c, TabContent::MaterialLibrary(_))).map_err(|e| e.with_param("tab"))
}

fn library_update(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use noshape_model::document::TabContent;
    use noshape_model::material_library::MaterialLibrary;
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = library_tab(od, a)?;
    let text = match (a.opt_str("path")?, a.opt_str("csv")?) {
        (Some(p), None) => std::fs::read_to_string(p).map_err(|e| OpError::param("path", &e.to_string()))?,
        (None, Some(t)) => t.to_string(),
        _ => return Err(OpError::invalid("give one of `path` or `csv`")),
    };
    let field = if a.get("path").is_some() { "path" } else { "csv" };
    let lib = MaterialLibrary::from_csv(&text).map_err(|e| OpError::param(field, &format!("Could not read the material library: {e}")))?;
    let n = lib.materials.len();
    od.session.edit_tab(tab, ap::UPDATE_MATERIAL_LIBRARY, |c| {
        if let TabContent::MaterialLibrary(l) = c {
            *l = lib;
        }
    })?;
    Ok(json!({ "materials": n }).into())
}

fn library_export(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use noshape_model::document::TabContent;
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = library_tab(od, a)?;
    let Some(TabContent::MaterialLibrary(lib)) = od.doc().tab(tab).map(|t| &t.content) else { unreachable!() };
    let csv = lib.to_csv();
    match a.opt_str("path")? {
        Some(p) => {
            std::fs::write(p, &csv).map_err(|e| OpError::param("path", &format!("Export failed: {e}")))?;
            Ok(json!({ "path": p, "materials": lib.materials.len() }).into())
        }
        None => Ok(json!({ "csv": csv, "materials": lib.materials.len() }).into()),
    }
}

fn set_material(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let bodies = parts_arg(od, tab, a, "parts")?;
    let (name, density) = match (a.opt_str("material")?, a.opt_f64("density")?) {
        (Some(n), Some(d)) => {
            if d <= 0.0 {
                return Err(OpError::param("density", "must be greater than zero (kg/m³)"));
            }
            (n.trim().to_string(), d)
        }
        (Some(n), None) => {
            let lib = a.opt_str("library")?;
            let m = ap::library_materials(od.doc())
                .into_iter()
                .find(|m| m.name.eq_ignore_ascii_case(n.trim()) && lib.is_none_or(|l| m.library.eq_ignore_ascii_case(l)))
                .ok_or_else(|| OpError::param("material", "no such library material (see material_list), or give `density` for a custom one"))?;
            (m.name, m.density)
        }
        (None, _) => return Err(OpError::param("material", "a material name")),
    };
    if name.is_empty() {
        return Err(OpError::param("material", "a material name"));
    }
    edit_studio(od, tab, ap::ASSIGN_MATERIAL, |ps| {
        ap::assign_material(ps, &bodies, &name, density);
        Ok(())
    })?;
    Ok(json!({ "parts": bodies.iter().map(refs::body_id).collect::<Vec<_>>(), "material": name, "density_kg_m3": density }).into())
}

fn set_appearance(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let rgb = match a.get("color").filter(|c| !c.is_null()) {
        None => None,
        Some(Value::String(h)) => Some(ap::parse_hex(h).ok_or_else(|| OpError::param("color", &format!("`{h}` is not a colour: \"#rrggbb\" (e.g. \"#e51919\") or [r, g, b] from 0 to 255")))?),
        Some(Value::Array(c)) if c.len() == 3 => {
            let ch = |i: usize| c[i].as_u64().filter(|v| *v <= 255).map(|v| v as u8).ok_or_else(|| OpError::param("color", "[r, g, b] with 0–255"));
            Some([ch(0)?, ch(1)?, ch(2)?])
        }
        Some(_) => return Err(OpError::param("color", "\"#rrggbb\" or [r, g, b]")),
    };
    let transparency = a.opt_f64("transparency")?;
    if transparency.is_some_and(|t| !(0.0..=1.0).contains(&t)) {
        return Err(OpError::param("transparency", "0 to 1"));
    }
    let tess = match a.opt_str("tessellation")? {
        Some(t) => Some(TESS.iter().find(|x| x.0 == t).map(|x| x.1).ok_or_else(|| OpError::param("tessellation", "unknown quality"))?),
        None => None,
    };
    if tess.is_some() && a.get("parts").is_none() {
        return Err(OpError::param("tessellation", "only parts have a tessellation quality: give `parts`"));
    }
    let change = ap::AppearanceChange { rgb, transparency: transparency.map(|t| t as f32), tessellation: tess };
    if change == ap::AppearanceChange::default() {
        return Err(OpError::invalid("give `color`, `transparency` or (for parts) `tessellation`"));
    }
    let targets = match (a.get("parts"), a.get("faces"), a.opt_str("feature")?, a.opt_array("features")?) {
        (Some(_), None, None, None) => vec![AppearanceEditTarget::Parts(parts_arg(od, tab, a, "parts")?)],
        (None, Some(_), None, None) => vec![AppearanceEditTarget::Faces(a.array("faces")?.iter().enumerate().map(|(i, v)| refs::parse(v).map_err(|e| e.with_param(format!("faces[{i}]")))).collect::<Result<_, _>>()?, None)],
        (None, None, Some(f), None) => vec![AppearanceEditTarget::Feature(doc::find_feature(doc::studio(od.doc(), tab)?, f).map_err(|e| e.with_param("feature"))?, None)],
        // "Add appearance to 2 features…" / "Edit appearance of 2 sketches…": each its own feature appearance.
        (None, None, None, Some(list)) if !list.is_empty() => {
            let ps = doc::studio(od.doc(), tab)?;
            list.iter().enumerate().map(|(i, v)| doc::find_feature(ps, v.as_str().unwrap_or_default()).map(|f| AppearanceEditTarget::Feature(f, None)).map_err(|e| e.with_param(format!("features[{i}]")))).collect::<Result<_, _>>()?
        }
        (None, None, None, Some(_)) => return Err(OpError::param("features", "at least one feature")),
        _ => return Err(OpError::invalid("give one of `parts`, `faces`, `feature` or `features`")),
    };
    let r = od.regenerate_unmeshed(tab, None)?;
    let mut set: Vec<Value> = Vec::new();
    edit_studio(od, tab, ap::EDIT_APPEARANCE, |ps| {
        let shown = ap::ShownColors::new(ps, &r.display.bodies);
        for target in &targets {
            set.extend(ap::apply_appearance(ps, target, &change, &shown, &r.display.pieces).into_iter().map(color_json));
        }
        Ok(())
    })?;
    // One colour for all, or each target's own.
    let mut out = match set.split_first() {
        None => json!({}),
        Some((one, rest)) if rest.iter().all(|c| c == one) => one.clone(),
        Some(_) => json!({ "colors": set }),
    };
    if let Some(name) = tess.and_then(tess_name) {
        out["tessellation"] = json!(name);
    }
    Ok(out.into())
}

fn appearance_row(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let n = doc::studio(od.doc(), tab)?.appearances.len();
    let index = a.opt_u64("index")?.ok_or_else(|| OpError::param("index", "required: the appearance's index (part_appearances)"))? as usize;
    if index >= n {
        return Err(OpError::param("index", &format!("an index below {n} (part_appearances)")));
    }
    if let Some(name) = a.opt_str("name")? {
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(OpError::param("name", "Name cannot be empty."));
        }
        edit_studio(od, tab, ap::RENAME_APPEARANCE, |ps| {
            ps.appearances[index].name = Some(name.clone());
            Ok(())
        })?;
    }
    if let Some(on) = a.get("suppressed").map(|v| v.as_bool().ok_or_else(|| OpError::param("suppressed", "true or false"))).transpose()? {
        edit_studio(od, tab, if on { ap::SUPPRESS_APPEARANCE } else { ap::UNSUPPRESS_APPEARANCE }, |ps| {
            ps.appearances[index].suppressed = on;
            Ok(())
        })?;
    }
    appearances(ctx, a)
}

fn remove_appearance(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    if a.get("parts").is_some() {
        let bodies = parts_arg(od, tab, a, "parts")?;
        let r = od.regenerate_unmeshed(tab, None)?;
        edit_studio(od, tab, ap::EDIT_APPEARANCE, |ps| {
            for b in &bodies {
                ap::reset_part_appearance(ps, b, &r.display.pieces);
            }
            Ok(())
        })?;
    }
    if let Some(list) = a.opt_array("appearances")? {
        let n = doc::studio(od.doc(), tab)?.appearances.len();
        let mut idx: Vec<usize> = list.iter().enumerate().map(|(i, v)| v.as_u64().map(|x| x as usize).filter(|x| *x < n).ok_or_else(|| OpError::param(&format!("appearances[{i}]"), &format!("an index below {n}")))).collect::<Result<_, _>>()?;
        // Highest first, so the others keep their index.
        idx.sort_unstable_by(|x, y| y.cmp(x));
        idx.dedup();
        for i in idx {
            edit_studio(od, tab, ap::REMOVE_APPEARANCE, |ps| {
                ap::remove_appearance(ps, i);
                Ok(())
            })?;
        }
    }
    appearances(ctx, a)
}

fn appearances(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let r = od.regenerate_unmeshed(tab, None)?;
    let ps = doc::studio(od.doc(), tab)?;
    let parts: Vec<Value> = r
        .display
        .bodies
        .iter()
        .map(|b| {
            let p = ps.part_properties.get(&b.id);
            let mut j = json!({ "id": refs::body_id(&b.id), "name": b.name, "material": p.and_then(|p| p.material.clone()), "density_kg_m3": p.and_then(|p| p.density) });
            if let Some(ap) = p.and_then(|p| p.appearance) {
                j["appearance"] = color_json(ap.color);
            }
            if let Some(t) = p.and_then(|p| p.tessellation).and_then(tess_name) {
                j["tessellation"] = json!(t);
            }
            j
        })
        .collect();
    let other: Vec<Value> = ps
        .appearances
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let mut j = color_json(x.color);
            j["index"] = json!(i);
            j["name"] = json!(ap::face_appearance_name(&ps.appearances, i));
            if x.suppressed {
                j["suppressed"] = json!(true);
            }
            match &x.target {
                noshape_model::partstudio::AppearanceTarget::Faces(f) => j["faces"] = json!(f.iter().map(refs::to_id).collect::<Vec<_>>()),
                noshape_model::partstudio::AppearanceTarget::Feature(f) => j["feature"] = json!(f.to_string()),
            }
            j
        })
        .collect();
    // An import's face colours that differ from the part's (live import-fidelity-1123: Mac mini 152 + 14, source Import 1).
    let imported: Vec<Value> = r
        .context
        .face_appearance
        .iter()
        .map(|(body, face, c)| {
            let mut j = color_json(*c);
            j["face"] = json!(refs::to_id(&Reference::Face((**face).clone())));
            j["part"] = json!(refs::body_id(body));
            j["source"] = json!(ps.feature(body.feature).map(|f| f.name.clone()));
            j
        })
        .collect();
    Ok(json!({ "parts": parts, "appearances": other, "imported": imported }).into())
}
