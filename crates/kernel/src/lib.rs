//! # noshape-kernel
//!
//! Safe Rust wrapper over OpenCascade (OCCT 8) for noshape: shapes and
//! topology exploration, geometry queries, construction from sketch data,
//! primitives, feature operations with full topological history, booleans,
//! tessellation, mass properties, HLR projection and file I/O.
//!
//! The kernel knows nothing about features: the model layer composes these
//! operations and uses [`History`] to carry persistent names.
//!
//! Every OCCT exception is caught at the C++ bridge boundary and returned as
//! a [`KernelError`]; no operation panics on modeling failures.
//!
//! Sub-shapes are referred to by index in `TopExp::MapShapes` order
//! ([`Shape::sub_shapes`]), consistently across history records,
//! tessellation ranges and HLR source edges.

// `!(x > 0.0)` is used deliberately to also reject NaN inputs.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

/// The OCCT patch set this build's OCCT carries (a hash of `patches/occt`).
pub const OCCT_PATCHES: &str = env!("NOSHAPE_OCCT_PATCHES");

#[allow(dead_code)]
mod ffi;
mod brep_bridge;
mod mesh_bridge;
mod mesh_bridge_closed;
pub use mesh_bridge::{set_rust_mesh, set_rust_mesh_everywhere};

/// Rhino (.3dm) export is built in (openNURBS, OPENNURBS_ROOT at build time).
pub const RHINO_EXPORT: bool = cfg!(noshape_opennurbs);

/// noshape's version as files and the agent API report it: the release
/// tag the release workflow stamps (`NOSHAPE_VERSION`, "0.4.8"), else the
/// crate's (dev builds); the app shows the same (qa VERSION-0.4.6).
pub const VERSION: &str = match option_env!("NOSHAPE_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

pub mod blend_corpus;
pub mod bool_corpus;
pub mod boolean;
pub mod construct;
pub mod error;
pub mod geom;
pub mod history;
pub mod hlr;
pub mod io;
pub mod mesh;
mod mesh_repair;
pub mod ops;
pub mod props;
pub mod rim_chamfer;
mod rounds;
pub mod shape;
mod step_out;
pub mod surfacing;
pub mod transform;

pub use noshape_brep::nurbs::NurbsSurface;
pub use brep_bridge::{brep_body, stop_state, with_stop_state, StopState, last_ahead, last_blend_decline, last_marched, last_rust_decline, reset_blend_decline, set_boolean_march, set_boolean_no_tree, set_boolean_slab, set_rust_blend, set_rust_boolean, set_rust_boolean_only};
pub use boolean::{
    BooleanOp, BooleanOptions, Glue, boolean, common, common_sure, cut, fuse, fuse_all, imprint, imprint_kept, right_cut, mark_kept_edges, mark_kept_ends, project_curves, section, face_pair_sections,
    kernel_profile_mark, last_boolean_path, set_kernel_profile, exit_now, last_unify_path, section_caps, set_parallel_booleans, section_plane, section_wires, split, split_by_plane, split_on, unify_same_domain, unify_same_domain_whole, unify_same_domain_precise, join_edges, join_edges_at, merge_on_surfaces, join_across_closure, merge_coincident_revolutions, collapse_short_edges, canonical_edges, Conic, join_target_seam_splits, unify_edges, with_blend_budget, with_call_budget, with_section_work, with_work, with_work_counted, last_section_work, with_cancel, with_deadline, thread_cancelled, DeclineScope,
};
pub use construct::*;
pub use error::{KernelError, Result};
pub use geom::{BSplineCurveData, BoundingBox, Curve, EdgeInfo, FaceProjection, HelixFit, Plane, PointClass, Surface};
pub use history::{History, HistoryRecord, OpResult, Relation};
pub use hlr::{EdgeClass, ProjectedEdge, Visibility, project_hlr, project_hlr_raw, project_hlr_with, with_hlr_exact_work};
pub use io::{
    ExportShape, ImportedShape, LengthUnit, StepOptions, StepSchema, StlFormat, read_brep, read_iges, read_mesh, read_step, split_connected_pieces, split_touching_faces, exact_edges, straighten_edges, concat_edges, write_brep,
    rhino_brep_count, write_acis, write_iges, write_iges_assembly, write_iges_parts, write_iges_parts_as, write_jt, write_obj, write_obj_mesh, write_parasolid, write_parasolid_assembly, write_parasolid_bare, write_parasolid_parts, write_parasolid_version, PARASOLID_VERSIONS, write_pvz, read_parasolid, read_parasolid_parts, read_native_parts, read_native_parts_configuration, read_native_assembly, read_native_assembly_in, extract_zip, NativeComponent, read_acis_parts, read_jt_parts, read_rhino_parts, read_pvz, read_pvz_parts, read_3mf_parts, mesh_group_parts, read_pvz_instances, read_step_assembly, read_step_assembly_nested, read_iges_assembly, read_iges_assembly_nested, read_iges_parts, read_step_pmi, PartPmi, PmiDatum, PmiKind, PmiDimension, PmiPresentation, StepNesting, NestChild, read_parasolid_assembly, read_parasolid_assembly_nested, write_step_assembly, StepAssembly, StepInstance, PvzInstance, read_mesh_bodies, write_rhino, write_step, write_step_shapes, write_step_with, write_stl, write_stl_mesh, with_shape_blobs, with_shape_codec, ShapeCodec, MOVED,
};
pub use mesh::{EdgeRange, FaceRange, MeshOptions, Tessellation, mesh_cache_faces, tessellate, tessellate_closed, tessellate_export, tessellate_with};
pub use mesh_repair::{drop_cancelling_pairs, open_sides, orient_by_neighbours, repair_folded_faces};
pub use ops::*;
pub use props::{Distance, MassProperties, PropsKind, angle_between, distance, face_lies_on, faces_volume_about, linear_properties, mass_properties, mass_property_bounds, part_distance, point_distances, surface_properties, touch_mesh, touching, touching_meshed, volume_centre_estimate, volume_change, volume_change_estimate, volume_estimate, area_estimate, volume_properties};
pub use shape::{AncestorMap, Orientation, Shape, ShapeType, ShownTopology};
pub use surfacing::{
    BSplineCurve2dData, BSplineSurfaceData, Developable, Placement2d, SurfaceFit, SurfaceFitOptions, bspline_surface_from_grid, fit_surface,
    isocline_curves, make_bspline_surface, max_deviation, wrap_faces,
};
pub use transform::{Transform, transform};

/// Re-export of the math types used in the API.
pub use glam::{DMat3, DMat4, DVec2, DVec3};
