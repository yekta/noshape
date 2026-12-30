#pragma once
// A Shell's wall from its faces' offset sheets (shell_sheets.cpp).
#include <gp_Pnt.hxx>
#include <TopoDS_Face.hxx>
#include <string>
#include <vector>

#include <BRepTools_History.hxx>
#include <TopoDS_Shape.hxx>

namespace noshape {
// `solid` hollowed inward by `t` without `removed`: every kept face's offset, run on past the face, splits space; the
// cells outside the wall are the cavity, cut out of the solid. `faces` gets each cavity face with the face it is the
// offset of; `why` the reason it can't be built (false). Folding: only where a kept face's offset folds or a kept face is
// a free-form tube, all the sheets and then, if the one that failed may bound no cavity, without those that don't. Late,
// after the other ways: what `left` says is still to try.
enum class SheetTry { Folding, Early, Late }; // (Early: before the slabs, one go with all the sheets)
struct SheetTries
{
  bool              all = true, fewer = true; // (all of them; without those that bound no cavity)
  std::vector<char> dead;                     // (which kept faces' bound none, once looked for)
  bool              nothing = false;          // (all of them made, and no cell they cut is a cavity's: the walls fill the part)
  bool              large = false;            // (a large part's: its last try with all of them is a short one)
  uint64_t          making = UINT64_MAX;      // (given up when making them alone takes more steps)
  bool              after_slabs = false;      // (nothing here the slabs don't build sooner)
};
bool shell_by_sheets(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, TopoDS_Shape& result,
                     occ::handle<BRepTools_History>& history, std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& faces, std::string& why, SheetTry which, SheetTries& left);

// `face` without the edges and vertices inside it (INTERNAL or EXTERNAL ones; whole wires of them dropped); null where it has none.
TopoDS_Shape without_inner_edges(const TopoDS_Shape& face);

// Whether a kept face runs on smoothly into a removed one (`any`: also where the slabs do as well, by a free-form or a hollow opening).
bool opens_smoothly(const TopoDS_Shape& part, const std::vector<TopoDS_Shape>& removed, bool any = false);

// Whether a hollow face that is no cylinder ends at a sharp outer corner of two kept faces: its outward wall runs on
// bent there, which the slabs, going straight on, end short.
bool corner_runs_on_bent(const TopoDS_Shape& part, const std::vector<TopoDS_Shape>& removed, double t);

// Whether an outward wall reaches further off the part than it is thick where no sharp edge lets it.
bool sticks_out(const TopoDS_Shape& part, const std::vector<TopoDS_Shape>& removed, const TopoDS_Shape& wall, double t);

// How far the points are from a face as a Shell's check of its wall measures it, on all threads or this one (tests).
std::vector<double> sheet_distances(const TopoDS_Face& face, const std::vector<gp_Pnt>& points, bool threads);
} // namespace noshape
