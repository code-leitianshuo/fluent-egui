//! Minimal Android activity entry point for a Fluent application.

#[cfg(all(
    target_os = "android",
    any(feature = "android-native-activity", feature = "android-game-activity")
))]
mod activity {
    use eframe::egui;
    use fluent_egui::winui::{self, FluentTheme, ThemeConfig, WinUiExt};

    #[derive(Default)]
    struct AndroidApp {
        enabled: bool,
    }

    impl eframe::App for AndroidApp {
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            let root_size = ui.available_size();
            winui::content_frame_with_config(ThemeConfig::new(FluentTheme::Light)).show(ui, |ui| {
                ui.set_min_size(root_size);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(16))
                            .show(ui, |ui| {
                                ui.winui(|ui| {
                                    ui.page_header(
                                        "Fluent Android",
                                        "Activity-hosted Glow renderer",
                                    );
                                    ui.card("Device", "Android 7.0 and newer", |ui| {
                                        ui.toggle(&mut self.enabled, "Enable notifications");
                                    });
                                });
                            });
                    });
            });
        }
    }

    #[unsafe(no_mangle)]
    fn android_main(app: winit::platform::android::activity::AndroidApp) {
        winui::run_android(
            app,
            "Fluent Android",
            ThemeConfig::new(FluentTheme::Light),
            |_| AndroidApp::default(),
        )
        .expect("failed to start fluent-egui");
    }
}
