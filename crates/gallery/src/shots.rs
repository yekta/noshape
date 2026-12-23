use crate::{Gallery, fonts, pages::PAGES};
use ::gpui::HeadlessAppContext;
use gpui_kit::*;
use std::path::Path;
use std::sync::Arc;

/// Every page as `<dir>/<page>.png`, light on the left and dark on the right.
pub fn write(dir: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(dir)?;
    let text = Arc::new(gpui_wgpu::CosmicTextSystem::new("DM Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(gpui_kit::assets::Assets), || Ok(Some(Box::new(gpui_wgpu::WgpuHeadlessRenderer::new()?))));
    cx.update(|cx| {
        gpui_kit::component::init(cx);
        cx.text_system().add_fonts(fonts())
    })?;
    for (i, page) in PAGES.iter().enumerate() {
        let window = cx.open_window(size(px(1400.), px(page.height)), |_, cx| cx.new(|_| Gallery::new(i)))?;
        cx.run_until_parked();
        let file = dir.join(format!("{}.png", page.name.to_lowercase()));
        cx.capture_screenshot(window.into())?.save(&file)?;
        println!("{}", file.display());
    }
    Ok(())
}
