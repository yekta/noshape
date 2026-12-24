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
// offset of; `why` the reason it can't be built (false). `folding`: only where a kept face's
// offset folds or a kept face is a free-form tube; `waits`: none does, so not tried.
bool shell_by_sheets(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, TopoDS_Shape& result,
                     occ::handle<BRepTools_History>& history, std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& faces, std::string& why, bool folding, bool& waits);

// How far the points are from a face as a Shell's check of its wall measures it, on all threads or this one (tests).
std::vector<double> sheet_distances(const TopoDS_Face& face, const std::vector<gp_Pnt>& points, bool threads);
} // namespace noshape
