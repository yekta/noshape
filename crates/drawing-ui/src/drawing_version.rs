//! Drawing editor: a drawing opened in a version is view only (live hm1228-drw-panelctl, two takes). Views can be
//! selected and their properties read; notes, dimensions and tables can't be selected, and no tool starts.
use crate::drawing_view::*;
use gpui_kit::*;
use noshape_model::drawing::build::PickTarget;
use noshape_scene::drawing_tools::Sel;

impl DrawingEditor {
    pub(crate) fn view_only(&self, cx: &App) -> bool {
        self.doc.read(cx).session.read_only()
    }

    /// What `hover` is in a version: the view it's on, or the empty sheet.
    pub(crate) fn view_only_hover(&self, hover: Option<u32>) -> Option<u32> {
        let picks = &self.built.as_ref()?.picks;
        let view = picks.get(hover? as usize)?.view()?;
        picks.iter().position(|t| *t == PickTarget::View(view)).map(|i| i as u32)
    }

    pub(crate) fn view_only_double_click(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.hover.and_then(|h| self.built.as_ref()?.picks.get(h as usize)?.view());
        match view {
            Some(v) => {
                self.selection = vec![Sel::View(v)];
                self.open_view_props(v, window, cx);
            }
            None => self.open_sheet_props(self.sheet, window, cx),
        }
    }

    /// A view's menu, or the empty sheet's.
    pub(crate) fn view_only_entries(&mut self, pick: Option<u32>, cx: &mut Context<Self>) -> Vec<MenuEntry> {
        let fit = || MenuEntry::item("Zoom to fit", |t: &mut Self, _, cx| t.zoom_to_fit(cx));
        if let Some(Sel::View(id)) = self.view_only_hover(pick).and_then(|p| self.sel_of_pick(p)) {
            if !self.selection.contains(&Sel::View(id)) {
                self.selection = vec![Sel::View(id)];
                self.redraw(cx);
            }
            let mut out = vec![MenuEntry::item("View properties...", move |t, w, cx| t.open_view_props(id, w, cx))];
            out.extend(self.replication_entries(id).into_iter().take(1));
            out.push(fit());
            return out;
        }
        let sheet = self.sheet;
        vec![
            MenuEntry::item("Sheet properties...", move |t, w, cx| t.open_sheet_props(sheet, w, cx)),
            MenuEntry::item("Drawing properties...", |t, _, cx| t.open_drawing_props(cx)),
            MenuEntry::Separator,
            fit(),
            MenuEntry::item("Zoom to window", |t, _, cx| t.start_zoom_window(cx)),
            MenuEntry::item("Zoom to sheet", |t, _, cx| t.zoom_to_fit(cx)),
        ]
    }

    /// A panel's fields as they read in a version: greyed, and no press reaches them.
    pub(crate) fn view_only_fields(&self, fields: Div, cx: &App) -> Div {
        if !self.view_only(cx) {
            return fields;
        }
        div().relative().child(fields.opacity(noshape_ui::faded(0.5))).child(div().absolute().inset_0().occlude())
    }
}
