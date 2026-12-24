//! The components gallery (docs/DESIGN.md): `cargo run -p noshape-gallery`. Saving a file in crates/theme/themes updates
//! it. `cargo run -p noshape-gallery --features shots -- --shots <dir>` writes its pages as pictures without a display.

mod pages;
#[cfg(feature = "shots")]
mod shots;
mod themes;

use gpui_kit::component::StyledExt as _;
use gpui_kit::*;
use noshape_theme::{Theme, scoped};
use noshape_ui::{paint, segmented, t};
use std::borrow::Cow;

pub(crate) struct Gallery {
    /// Shown side by side.
    themes: [&'static Theme; 2],
    page: usize,
}

impl Gallery {
    pub(crate) fn new(page: usize) -> Self {
        Gallery { themes: themes::load().unwrap_or_else(|e| panic!("{e}")), page }
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        let page = &pages::PAGES[self.page];
        let half = |theme: &'static Theme| {
            scoped(theme, || {
                let this = this.clone();
                let tabs = segmented(format!("pages-{}", theme.name), pages::PAGES.iter().map(|p| p.name.into()), self.page, move |i, _, cx| {
                    this.update(cx, |this, cx| {
                        this.page = i;
                        cx.notify();
                    })
                    .ok();
                });
                div()
                    .id(SharedString::from(&theme.name))
                    .v_flex()
                    .flex_1()
                    .h_full()
                    .overflow_y_scroll()
                    .gap(px(t().space.lg))
                    .p(px(t().space.xl))
                    .bg(paint(t().surface.app))
                    .font_family(SharedString::from(&t().font.ui[0]))
                    .text_size(px(t().font.size.body))
                    .line_height(relative(t().font.line.normal))
                    .text_color(paint(t().text.primary))
                    .child(tabs)
                    .children((page.draw)(cx))
            })
        };
        div().h_flex().items_start().size_full().children(self.themes.map(half))
    }
}

pub(crate) fn fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../../app/assets/fonts/DMSans-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../../app/assets/fonts/DMSans-Medium.ttf")),
        Cow::Borrowed(include_bytes!("../../app/assets/fonts/DMSans-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../../app/assets/fonts/DMSans-Bold.ttf")),
    ]
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--shots") {
        #[cfg(feature = "shots")]
        return shots::write(args.get(1).map_or("gallery-shots".as_ref(), |dir| dir.as_ref()));
        #[cfg(not(feature = "shots"))]
        anyhow::bail!("build the gallery with --features shots");
    }
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(|cx| {
        gpui_kit::component::init(cx);
        cx.text_system().add_fonts(fonts()).expect("the gallery's fonts");
        let bounds = Bounds::centered(None, size(px(1400.), px(900.)), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        cx.open_window(options, |_, cx| {
            cx.new(|cx| {
                themes::watch(cx);
                Gallery::new(0)
            })
        })
        .expect("a window");
        cx.activate(true);
    });
    Ok(())
}
