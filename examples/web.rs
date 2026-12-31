//! Minimal browser-hosted Fluent application.

#[cfg(all(target_arch = "wasm32", feature = "web"))]
mod browser {
    use eframe::egui;
    use fluent_egui::winui::{self, FluentTheme, ThemeConfig, WinUiExt};

    #[derive(Default)]
    struct WebApp {
        enabled: bool,
    }

    impl eframe::App for WebApp {
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            let root_size = ui.available_size();
            winui::content_frame_with_config(ThemeConfig::new(FluentTheme::Light)).show(ui, |ui| {
                ui.set_min_size(root_size);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(20))
                            .show(ui, |ui| {
                                ui.winui(|ui| {
                                    ui.page_header("Fluent Web", "Glow / WebGL 2");
                                    ui.card("Browser", "Chromium 80 and newer", |ui| {
                                        ui.toggle(&mut self.enabled, "Enable notifications");
                                    });
                                });
                            });
                    });
            });
        }
    }

    thread_local! {
        static RUNNER: std::cell::RefCell<Option<eframe::WebRunner>> = const {
            std::cell::RefCell::new(None)
        };
    }

    #[wasm_bindgen::prelude::wasm_bindgen]
    pub async fn start(canvas: web_sys::HtmlCanvasElement) -> Result<(), wasm_bindgen::JsValue> {
        let runner = winui::start_web(canvas, ThemeConfig::new(FluentTheme::Light), |_| {
            WebApp::default()
        })
        .await?;
        RUNNER.with(|slot| *slot.borrow_mut() = Some(runner));
        Ok(())
    }
}

fn main() {}
