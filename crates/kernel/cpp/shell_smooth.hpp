#pragma once
// The inner wall of a Shell whose kept faces all run smoothly into each other (shell_smooth.cpp).
#include <string>
#include <utility>
#include <vector>

#include <BRepOffset_MakeSimpleOffset.hxx>
#include <TopoDS_Face.hxx>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>

#include "noshape-kernel/cpp/noshape_occt.hpp"

namespace noshape {
struct SmoothWall
{
  TopoDS_Solid                                     wall;
  std::vector<std::pair<TopoDS_Face, TopoDS_Face>> inner; // (a face of the cavity, the kept face it is the offset of)
  std::vector<std::pair<TopoDS_Face, TopoDS_Face>> rims;  // (a removed face, a piece of it that is left)
};
// Kept faces that run smoothly into each other, and their simple offset.
struct SmoothGroup
{
  TopoDS_Shell                open;
  BRepOffset_MakeSimpleOffset offset;
};
// `open`'s faces in groups that hang together over other edges than `sharp`, each group moved by `by`.
std::vector<SmoothGroup> smooth_groups(const TopoDS_Shell& open, const ShapeIMap& sharp, double by);
// The wall of thickness `t` of the solid bounded by `shell` without its faces `removed`, from the simple offsets of the
// others (`open`, all of them in `groups`, which meet at sharp convex edges): run on past each opening and cut by the
// openings' own faces, which may be curved and may meet each other; outwards cut by their planes. False with the reason
// in `why` where it can't.
bool smooth_wall(const TopoDS_Shape& shell, const TopoDS_Shell& open, const ShapeIMap& removed, std::vector<SmoothGroup>& groups, double t, bool outward,
                 SmoothWall& out, std::string& why);
} // namespace noshape
