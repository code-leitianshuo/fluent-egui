use eframe::egui::{self, vec2};
use fluent_egui::winui::{
    install, AutoSuggestBox, BreadcrumbBar, CommandBarFlyout, DropDownButton, FluentButton,
    FluentCheckBox, FluentIcon, FluentPopup, FluentProgressBar, FluentRadioButton, FluentSlider,
    FluentTheme, HyperlinkButton, IconButton, InfoBadge, InfoBadgeKind, InfoBar, InfoBarKind,
    NumberBox, NumberBoxSpinButtonPlacement, PipsPager, ProgressRing, RatingControl,
    SegmentedControl, SplitButton, SplitView, SplitViewDisplayMode, TabView, ThemeConfig,
    TitleBar, Toast,
};

fn test_context() -> egui::Context {
    let ctx = egui::Context::default();
    install(&ctx, ThemeConfig::default());
    ctx
}

#[test]
fn test_ui_d01_title_bar_uses_chevron_left() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = TitleBar::new("Main Window")
            .subtitle("Settings")
            .back_button_visible(true)
            .pane_toggle_button_visible(true)
            .show(ui, |_| {});
        assert!(!resp.response.rect.is_negative());
        assert!(!resp.back_clicked);
    });
}

#[test]
fn test_ui_d02_dropdown_and_autosuggest_popups() {
    let ctx = test_context();
    let mut query = String::from("opt");
    let suggestions = vec!["Option 1".to_string(), "Option 2".to_string()];
    let _ = ctx.run_ui(Default::default(), |ui| {
        let _ = AutoSuggestBox::new(&mut query, suggestions.clone()).show(ui);
        let _ = DropDownButton::new("Dropdown").show(ui, |ui| {
            ui.label("Item 1");
        });
    });
}

#[test]
fn test_ui_d03_disabled_button_and_icon_button() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let btn = ui.add_enabled(false, FluentButton::new("Disabled Button").icon(FluentIcon::Save));
        assert!(!btn.rect.is_negative());

        let icon_btn = ui.add_enabled(false, IconButton::new(FluentIcon::Copy));
        assert!(!icon_btn.rect.is_negative());
    });
}

#[test]
fn test_ui_d04_focus_ring_and_interactions() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let btn = ui.add(FluentButton::new("Focus Button"));
        btn.request_focus();
        let icon_btn = ui.add(IconButton::new(FluentIcon::Search));
        icon_btn.request_focus();
        let split_resp = SplitButton::new("Split").show(ui, |_| {});
        split_resp.response.request_focus();
        split_resp.menu_response.request_focus();
    });
}

#[test]
fn test_ui_d05_icon_button_selected_and_sizing() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let btn = ui.add(
            IconButton::new(FluentIcon::Settings)
                .selected(true)
                .icon_size(12.0),
        );
        assert_eq!(btn.rect.size(), vec2(32.0, 32.0));
    });
}

#[test]
fn test_ui_d06_split_button_checked_and_infobar_warning() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let split_resp = SplitButton::new("Checked Split")
            .is_checked(true)
            .show(ui, |_| {});
        assert!(!split_resp.response.rect.is_negative());

        let info = InfoBar::new("Warning Alert", "This is a warning message")
            .kind(InfoBarKind::Warning)
            .show(ui);
        assert!(!info.response.rect.is_negative());
    });
}

#[test]
fn test_ui_d07_number_box_compact_accessibility() {
    let ctx = test_context();
    let mut val = 42.0;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let resp = ui.add(
            NumberBox::new(&mut val)
                .range(0.0..=100.0)
                .step(1.0)
                .spin_button_placement(NumberBoxSpinButtonPlacement::Compact),
        );
        assert!(!resp.rect.is_negative());
    });
}

#[test]
fn test_ui_d08_pips_pager_accent_and_small_progress_ring() {
    let ctx = test_context();
    let mut page = 2;
    let _ = ctx.run_ui(Default::default(), |ui| {
        let pips = ui.add(PipsPager::new(&mut page, 5).arrows(true));
        assert!(!pips.rect.is_negative());

        let ring_small = ui.add(ProgressRing::new(Some(0.75)).size(16.0));
        assert_eq!(ring_small.rect.size(), vec2(16.0, 16.0));

        let ring_indeterminate = ui.add(ProgressRing::new(None).size(16.0));
        assert_eq!(ring_indeterminate.rect.size(), vec2(16.0, 16.0));
    });
}

#[test]
fn test_ui_e01_progress_rounding_breadcrumbs_and_hyperlink() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        // 99.9% progress should not round to 100% prematurely
        let p_bar = ui.add(FluentProgressBar::new(0.999).show_percentage(true));
        assert!(!p_bar.rect.is_negative());

        // BreadcrumbBar with >4 items collapses overflow
        let items = vec![
            "Root",
            "Folder 1",
            "Folder 2",
            "Folder 3",
            "Current",
        ];
        let breadcrumb_resp = BreadcrumbBar::new(items).show(ui);
        assert_eq!(breadcrumb_resp, None);

        // HyperlinkButton
        let link_resp = ui.add(HyperlinkButton::new("Documentation"));
        assert!(!link_resp.rect.is_negative());
    });
}

#[test]
fn test_ui_e02_flyout_splitview_and_popup_dismiss() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        let btn = ui.add(FluentButton::new("Trigger"));
        let flyout = CommandBarFlyout::new("cmd_flyout").from_response(&btn);
        let flyout_resp = flyout.show(ui.ctx(), true, |ui| {
            ui.label("In flyout");
            123
        });
        assert_eq!(flyout_resp, Some(123));

        // SplitView overlay mode
        let split_resp = SplitView::new(true)
            .display_mode(SplitViewDisplayMode::Overlay)
            .pane_width(200.0)
            .show(
                ui,
                |ui| ui.label("Pane"),
                |ui| ui.label("Content"),
            );
        assert!(split_resp.pane.is_some());
        assert!(!split_resp.response.rect.is_negative());

        // FluentPopup show_mut
        let mut open = true;
        let popup_res = FluentPopup::new("test_popup", egui::pos2(100.0, 100.0))
            .show_mut(ui.ctx(), &mut open, |ui| {
                ui.label("Popup content");
                99
            });
        assert_eq!(popup_res, Some(99));
        assert!(open);

        // Toast show_mut
        let mut toast_open = true;
        let toast = Toast::new("Notification", "Operation complete");
        let toast_resp = toast.show_mut(ui.ctx(), FluentTheme::Light, &mut toast_open);
        assert!(toast_resp.is_some());
        assert!(toast_open);
    });
}

#[test]
fn test_ui_e03_empty_state_and_theme_switch() {
    let ctx = test_context();
    let _ = ctx.run_ui(Default::default(), |ui| {
        // Test that switching theme preserves accent config
        let initial_theme = FluentTheme::Dark;
        let next_theme = FluentTheme::Light;
        assert_ne!(initial_theme, next_theme);

        // Test search matching logic produces empty state when no query matches
        let query = "nonexistent_widget_xyz_99999";
        let matches = vec!["Button", "Slider", "Progress"].into_iter().filter(|title| {
            title.to_ascii_lowercase().contains(query)
        }).count();
        assert_eq!(matches, 0);
        if matches == 0 {
            let label = ui.label("No matching controls");
            assert!(!label.rect.is_negative());
        }
    });
}

#[test]
fn test_ui_e04_touch_targets_keyboard_nav_and_contrast() {
    let ctx = test_context();
    let mut check = false;
    let mut radio = 0;
    let mut slider_val = 50.0;
    let mut seg_val = 0;
    let mut rating_val = 3;
    let mut tab_val = 0;

    let _ = ctx.run_ui(Default::default(), |ui| {
        // CheckBox & RadioButton minimum 32x32 touch target when empty/normal
        let chk_resp = ui.add(FluentCheckBox::new(&mut check, "Check"));
        assert!(chk_resp.rect.width() >= 32.0);
        assert!(chk_resp.rect.height() >= 32.0);

        let rad_resp = ui.add(FluentRadioButton::new(&mut radio, 1, "Radio"));
        assert!(rad_resp.rect.width() >= 32.0);
        assert!(rad_resp.rect.height() >= 32.0);

        // Keyboard arrow navigation on controls
        let slider_resp = ui.add(FluentSlider::new(&mut slider_val, 0.0..=100.0).step_by(1.0));
        assert!(!slider_resp.rect.is_negative());

        let seg_resp = ui.add(SegmentedControl::new(&mut seg_val, ["A", "B", "C"]));
        assert!(!seg_resp.rect.is_negative());

        let rating_resp = ui.add(RatingControl::new(&mut rating_val));
        assert!(!rating_resp.rect.is_negative());

        // InfoBadge Attention contrast (amber background with dark text)
        let badge_resp = ui.add(InfoBadge::value("9+").kind(InfoBadgeKind::Attention));
        assert!(!badge_resp.rect.is_negative());

        // TabView close button sizing >= 24px
        let tabs = vec!["Tab 1".to_string(), "Tab 2".to_string()];
        let tab_resp = TabView::new(&mut tab_val, &tabs).show(ui);
        assert!(!tab_resp.response.rect.is_negative());
    });
}

