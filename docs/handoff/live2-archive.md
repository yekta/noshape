# live2 handoff archive

## Archived 12-14 from live2.md NEXT
00000. lead 00:1x constraints + Boolean flows + psui retakes DONE (gens l24/sk19/gen19.py,gen19b.py, l24/bo20/gen20.py):
   B1-B3 of the sketch seeds + constraints e3753c528f + Booleans b95cae3205 LANDED. QUEUED b54f3ada: ev1212-collinear +
      psui retakes folder-menu-{unpack,collapse-all,collapse-then-expand-all,-selected}, folder-rclick-menu,
      feature-row-new-folder (Enter = folder alone selected), sec386-add-plane (z 5: ADDS Section plane 2 (Front)),
      bs146-presel (EDGE/null is click-point dependent: (5,-20,0) SKETCH_ENTITY, (20,-20,0) EDGE, same id). All told.
   Live facts: live has NO Collinear tool (Coincident on 2 lines; moves BOTH lines); second pick moves (Concentric,
      H/V between points; H shifts x too); Normal moves the circle; Fix on a horizontal line's end + vertical drag:
      nothing, no undo step. Boolean: tab switches keep Tools picks; Intersect drops Targets, Subtract restores them;
      Intersect of apart parts = no error, Parts (0); edit Union->Subtract is one undo step.
   NO-CLICK-POINTER (REQUESTS, psui told): a checkbox set step already in state makes no mouse call; tooltips read at
      hover/no-click steps vanish after every wait.
   skasm REQUESTS DONE (Done lines): LINE-TANGENT-WHICH-SIDE = the tangent with the circle on the line's right, any pointer
      (probes l24/lt); TX199: the Font list is in-page and covers s21's point; an OS (xdotool, :122, page y +87) click
      picks a font, a runner CDP click passes under it (runner artefact). No open → live2 REQUESTS at 01:09.
   NEXT: more everyday seeds unless the lead redirects.
