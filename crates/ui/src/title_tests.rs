//! A dialog's title beside its ✓ and ✕: one line, two when it is long, and no more.

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Render, VisualTestContext, Window, WindowOptions, div, px};

const TITLES: [(&str, &str); 3] = [("one", "Shell"), ("two", "Insérer des pièces et des assemblages"), ("more", "A name that somebody gave to a feature of their own and that has room in no dialog at all, however it is set")];

struct Dialogs;

impl Render for Dialogs {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let button = |name: &'static str| div().debug_selector(move || name.into()).flex_none().size(px(t().form.action.size));
        let dialog = |(name, title): (&'static str, &'static str)| {
            let header = form_header().debug_selector(move || name.into());
            div().w(px(t().form.width)).child(header.child(form_title(div().debug_selector(move || format!("{name}-title"))).child(title)).child(button("yes")).child(button("no")))
        };
        div().flex().flex_col().children(TITLES.map(dialog))
    }
}

#[gpui::test]
fn a_long_title_takes_a_second_line_beside_the_buttons(cx: &mut TestAppContext) {
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let window = cx.update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Dialogs))).unwrap();
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let mut place = |id: &'static str| cx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
            let line = f32::from(text_line(18.));
            for (header, title, lines) in [("one", "one-title", 1.), ("two", "two-title", 2.), ("more", "more-title", 2.)] {
                let (header, title) = (place(header), place(title));
                assert_eq!(header.size.height, px(t().form.header.height), "{theme}: a header keeps its height");
                assert_eq!(f32::from(title.size.height), lines * line, "{theme}: {title:?}");
                assert!(title.top() >= header.top() && title.bottom() <= header.bottom(), "{theme}: {title:?} in {header:?}");
            }
            let cut: Vec<String> = cx.update(|window, _| window.cut_texts().into_iter().map(|(text, _)| text).collect());
            assert_eq!(cut, [TITLES[2].1], "{theme}: only what two lines can't hold ends in …");
        });
    }
}
