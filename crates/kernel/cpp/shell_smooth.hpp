#pragma once
// The inner wall of a Shell whose kept faces all run smoothly into each other (shell_smooth.cpp).
#include <string>
#include <utility>
#include <vector>

#include <BRepOffset_MakeSimpleOffset.hxx>
#include <TopoDS_Face.hxx>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>

#include "noshape_occt.hpp"

namespace noshape {
struct SmoothWall
{
  TopoDS_Solid                                     wall;
  std::vector<std::pair<TopoDS_Face, TopoDS_Face>> inner; // (a face of the cavity, the kept face it is the offset of)
  std::vector<std::pair<TopoDS_Face, TopoDS_Face>> rims;  // (a removed face, a piece of it that is left)
};
// The wall of thickness `t` of the solid bounded by `shell` without its faces `removed`, from the simple offset of the
// others (`open`, without `removed`): run on past each opening and cut by the openings' own faces, which may be curved
// and may meet each other. False with the reason in `why` where it can't.
bool smooth_wall(const TopoDS_Shape& shell, const TopoDS_Shell& open, const ShapeIMap& removed, BRepOffset_MakeSimpleOffset& offset, double t,
                 SmoothWall& out, std::string& why);
} // namespace noshape
