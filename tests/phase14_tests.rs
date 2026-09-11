use eframe::egui::{self, Pos2, Rect, TextureId, vec2};
use fluent_egui::winui::{
    combo_option, install, section_card, setting_row, text_box, AnimatedIcon, AutoSuggestBox,
    ColorGuidance, FluentButton, FluentIcon, FluentImage, FluentTheme, GalleryExample,
    GalleryPageHeader, PageTransition, PipsPager, RelativePanel, RepeatButton, RichEditBox,
    ScrollViewer, SelectorBar, SoundControl, SplitView, TeachingTip, ThemeConfig, TitleBar,
    ToggleSwitch,
};

fn test_context() -> egui::Context {
    let ctx = egui::Context::default();
    install(&ctx, ThemeConfig::default());
    ctx
}

#[test]
fn test_fluent_button_clipped_within_bounds() {
    // P14-01: FluentButton icon and text galley clipped to intersection of bounds and ui.clip_rect()
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(
            FluentButton::new("Extremely long button label that overflows")
                .icon(FluentIcon::Settings)
                .min_width(40.0),
        );
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_toggle_switch_safe_label_clip() {
    // P14-02: ToggleSwitch label safely clipped intersecting ui.clip_rect()
    let ctx = test_context();
    let mut on = true;
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.allocate_ui_with_layout(
            vec2(30.0, 20.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                let resp = ui.add(
                    ToggleSwitch::new(&mut on)
                        .label("A very long toggle switch header label"),
                );
                assert!(!resp.rect.is_negative());
            },
        );
    });
}

#[test]
fn test_combo_option_clipped() {
    // P14-03: combo_option galley safely clipped to item rect and ui.clip_rect()
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = combo_option(ui, "Extremely long combo option text", false);
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_section_card_label_wrapping() {
    // P14-04: section_card title and subtitle use egui::Label::new(...).wrap()
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        section_card(
            ui,
            FluentTheme::Light,
            "Section Title That Is Very Long And Needs Wrapping",
            "Section Subtitle That Explains The Entire Section With Many Words",
            |ui| {
                ui.label("Inner Content");
            },
        );
    });
}

#[test]
fn test_setting_row_label_wrapping_and_wide() {
    // P14-05: setting_row title and subtitle wrap, and wide layout clamps width
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        // Narrow container
        ui.allocate_ui_with_layout(
            vec2(100.0, 50.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                setting_row(
                    ui,
                    FluentTheme::Light,
                    "Very Long Setting Title Exceeding Width",
                    "Detailed Setting Description Exceeding Width",
                    |ui| {
                        ui.label("Action");
                    },
                );
            },
        );

        // Wide container (> 520px)
        ui.allocate_ui_with_layout(
            vec2(800.0, 50.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                setting_row(
                    ui,
                    FluentTheme::Light,
                    "Wide Setting Title",
                    "Wide Setting Description",
                    |ui| {
                        ui.label("Action");
                    },
                );
            },
        );
    });
}

#[test]
fn test_teaching_tip_label_wrapping() {
    // P14-06: TeachingTip title and message use egui::Label::new(...).wrap()
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = TeachingTip::new(
            "test_tip",
            "Long Tip Title That Should Wrap Properly",
            "Long Tip Message That Contains Detailed Guidance And Should Also Wrap Properly",
        )
        .target_rect(Rect::from_min_size(Pos2::ZERO, vec2(50.0, 50.0)))
        .show(ui.ctx(), FluentTheme::Light, true);
        assert!(!resp.primary_clicked);
    });
}

#[test]
fn test_pips_pager_clipped_rendering() {
    // P14-07: PipsPager chevrons and indicator pips safely clipped to ui.clip_rect()
    let ctx = test_context();
    let mut selected = 2;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(PipsPager::new(&mut selected, 10));
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_gallery_page_header_and_example_wrapping() {
    // P14-08: GalleryPageHeader and GalleryExample labels use wrap()
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let header_resp = GalleryPageHeader::new(
            "Gallery Control Page Long Header Title",
            "Gallery Control Page Detailed Description That Wraps Across Multiple Lines",
        )
        .show(ui);
        assert!(header_resp.favorite.is_some());

        let example_resp = GalleryExample::new("Example Title")
            .description("Example Description With Multiline Information")
            .show(ui, |ui| {
                ui.label("Sample element");
            });
        assert!(!example_resp.response.rect.is_negative());

        let opt_resp = GalleryExample::new("Example With Options")
            .description("Options Description")
            .show_with_options(
                ui,
                |ui| ui.label("Preview"),
                |ui| ui.label("Controls"),
            );
        assert!(!opt_resp.response.rect.is_negative());
    });
}

#[test]
fn test_color_guidance_tile_clipping() {
    // P14-09: brush_group tile clip rect intersected with ui.clip_rect()
    let ctx = test_context();
    let mut selected = 0;
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.allocate_ui_with_layout(
            vec2(120.0, 100.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ColorGuidance::new(&mut selected, FluentTheme::Light).show(ui);
            },
        );
    });
}

#[test]
fn test_title_bar_label_wrapping_and_response() {
    // P14-10: TitleBar title and subtitle wrapped, back/pane toggle marked changed
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = TitleBar::new("Extremely Long Application Title")
            .subtitle("Extremely Long Application Subtitle Text")
            .back_button_visible(true)
            .pane_toggle_button_visible(true)
            .show(ui, |ui| {
                ui.label("Trailing");
            });
        assert!(!resp.response.rect.is_negative());
    });
}

#[test]
fn test_split_view_negative_width_clamping() {
    // P14-11: SplitView pane_width and compact_pane_width clamped to max(0.0)
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = SplitView::new(true)
            .pane_width(-120.0)
            .compact_pane_width(-40.0)
            .show(
                ui,
                |ui| ui.label("Pane"),
                |ui| ui.label("Content"),
            );
        assert!(!resp.response.rect.is_negative());
    });
}

#[test]
fn test_autosuggest_box_negative_width_clamping() {
    // P14-12: AutoSuggestBox width clamped to max(0.0)
    let ctx = test_context();
    let mut text = String::new();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = AutoSuggestBox::new(&mut text, ["Alpha", "Beta", "Gamma"])
            .width(-150.0)
            .show(ui);
        assert!(!resp.response.rect.is_negative());
    });
}

#[test]
fn test_rich_edit_box_desired_rows_zero() {
    // P14-13: RichEditBox desired_rows clamped to max(1)
    let ctx = test_context();
    let mut content = "line 1\nline 2".to_string();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(RichEditBox::new(&mut content).desired_rows(0));
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_text_box_negative_width_clamping() {
    // P14-14: text_box helper width clamped to max(0.0)
    let ctx = test_context();
    let mut val = String::new();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = text_box(ui, &mut val, -80.0);
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_scroll_viewer_negative_max_height() {
    // P14-15: ScrollViewer max_height clamped to max(0.0)
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let inner_val = ScrollViewer::horizontal(-300.0).show(ui, |ui| {
            ui.label("Inner scroll content");
            42
        });
        assert_eq!(inner_val, 42);

        let inner_val2 = ScrollViewer::vertical(-300.0).show(ui, |ui| {
            ui.label("Inner scroll content vertical");
            100
        });
        assert_eq!(inner_val2, 100);
    });
}

#[test]
fn test_selector_bar_negative_width() {
    // P14-16: SelectorBar width clamped to max(0.0)
    let ctx = test_context();
    let mut selected = 0;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(SelectorBar::new(&mut selected, ["Item 1", "Item 2"]).width(-200.0));
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_animated_icon_negative_size() {
    // P14-17: AnimatedIcon negative size clamped to max(0.0) side and max(1.0) font size
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(AnimatedIcon::new(FluentIcon::Play, true).size(-50.0));
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_relative_panel_negative_size_clamping() {
    // P14-18: RelativePanelUi methods clamp size to max(Vec2::ZERO)
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let panel_resp = RelativePanel::new(vec2(300.0, 300.0)).show(ui, |panel| {
            let r1 = panel.put(vec2(10.0, 10.0), vec2(-20.0, -20.0), egui::Label::new("1"));
            let _ = panel.align_top_left(vec2(-10.0, -10.0), egui::Label::new("2"));
            let _ = panel.align_top_right(vec2(-10.0, -10.0), egui::Label::new("3"));
            let _ = panel.align_bottom_left(vec2(-10.0, -10.0), egui::Label::new("4"));
            let _ = panel.align_bottom_right(vec2(-10.0, -10.0), egui::Label::new("5"));
            let _ = panel.center_in_panel(vec2(-10.0, -10.0), egui::Label::new("6"));
            let _ = panel.right_of(&r1, 5.0, vec2(-10.0, -10.0), egui::Label::new("7"));
            let _ = panel.below(&r1, 5.0, vec2(-10.0, -10.0), egui::Label::new("8"));
            let _ = panel.left_of(&r1, 5.0, vec2(-10.0, -10.0), egui::Label::new("9"));
            let _ = panel.above(&r1, 5.0, vec2(-10.0, -10.0), egui::Label::new("10"));
        });
        assert!(!panel_resp.response.rect.is_negative());
    });
}

#[test]
fn test_fluent_image_negative_size() {
    // P14-19: FluentImage size clamped to max(Vec2::ZERO)
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(FluentImage::new(TextureId::Managed(0), vec2(-100.0, -100.0)));
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_gallery_header_zero_available_width() {
    // P14-20: GalleryPageHeader safe when available_width is 0.0 or negative
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        ui.allocate_ui_with_layout(
            vec2(0.0, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let resp = GalleryPageHeader::new("Title", "Description").show(ui);
                assert!(resp.favorite.is_some());
            },
        );
    });
}

#[test]
fn test_repeat_button_invalid_repeats_per_second() {
    // P14-21: RepeatButton non-positive or non-finite repeats_per_second filtered to 1.0
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        for &rate in &[0.0_f64, -5.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let resp = ui.add(RepeatButton::new("Repeat").repeats_per_second(rate));
            assert!(!resp.rect.is_negative());
        }
    });
}

#[test]
fn test_page_transition_invalid_duration() {
    // P14-22: PageTransition non-positive or non-finite duration guarded
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        for &dur in &[0.0_f32, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let resp = PageTransition::new("test_key", 1)
                .duration(dur)
                .show(ui, |ui| {
                    ui.label("Transition");
                });
            assert!(!resp.response.rect.is_negative());
        }
    });
}

#[test]
fn test_sound_control_volume_clamping_and_non_finite() {
    // P14-23: SoundControl normalizes volume to 0..=100 and guards against NaN/Inf
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let mut vol_high = 150.0;
        let mut muted = false;
        let _ = SoundControl::new(&mut vol_high, &mut muted).show(ui);
        assert_eq!(vol_high, 100.0);

        let mut vol_low = -20.0;
        let _ = SoundControl::new(&mut vol_low, &mut muted).show(ui);
        assert_eq!(vol_low, 0.0);

        let mut vol_nan = f32::NAN;
        let _ = SoundControl::new(&mut vol_nan, &mut muted).show(ui);
        assert_eq!(vol_nan, 0.0);

        let mut vol_inf = f32::INFINITY;
        let _ = SoundControl::new(&mut vol_inf, &mut muted).show(ui);
        assert_eq!(vol_inf, 0.0);
    });
}
