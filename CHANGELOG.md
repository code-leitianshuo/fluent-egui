# fluent-egui changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

**Read this in other languages:** [English](CHANGELOG.md) | [中文](CHANGELOG_zh.md)

## [released]

## [0.1.2] - 2026-12-31

### Added

- Added `FluentIconEntry::display_glyph(&self) -> char` with a 927-entry cross-platform mapping (`src/winui/icon_catalog_map.rs`) so Segoe Fluent/MDL2 codepoints display accurate icons on non-Windows platforms via `FluentSystemIcons-CrossPlatform.ttf`.
- Embedded `NotoSansSC-Medium` (SIL Open Font License, `src/assets/NOTO_SANS_SC_OFL.txt`) and registered it as a fallback for both proportional and monospace font families.
- Added responsive narrow-window sidebar drawer toggling (`< 720px`) in the Gallery demo (`examples/demo.rs`).
- Expanded GitHub Actions `quality` job to run formatting, clippy, unit/integration tests, doctests, and API docs on both `ubuntu-latest` and `windows-latest`.
- Added regression unit tests covering `contrast_foreground`, non-finite `material_opacity`, cross-platform icon catalog remapping, `ColorPicker` alpha/non-ASCII safety, `PipsPager` capping, `InfoBadge` CJK sizing, and full-width `GalleryExample`.

### Changed

- Bumped crate version to `0.1.2` (and Android demo `versionCode` to `3`, `versionName` to `0.1.2`).
- Defaulted `ThemeConfig::material_opacity` to `1.0` on non-Windows targets (keeping `0.70` on Windows), keeping `nav_bg` opaque when backdrops are disabled or non-Acrylic outside Windows to eliminate murky `#DEDEDE` light-mode compositing.
- Disabled window transparency and 4x MSAA by default on non-Windows targets (preventing `NoGlutinConfigs(BadConfig)` crashes on Linux X11/Xvfb/software GL) and used opaque `app_bg` clear colors whenever a native backdrop is not active.
- Cached decompressed embedded fonts via `OnceLock` and synced window light/dark theme cross-platform inside `sync_window_backdrop`.
- Improved keyboard focus rings, disabled/pressed visuals, ellipsis truncation, and `WidgetInfo` accessibility metadata across `FluentButton`, `DropDownButton`, `SplitButton`, `ToggleSwitch`, `SegmentedControl`, `FluentSlider` (vertical), `FlyoutButton`, `SettingsNavigationRow`, `SettingsChoiceRow`, `SettingsExpander`, `TriStateCheckBox`, `FluentCheckBox`, `FluentRadioButton`, `ProgressRing`, `InfoBar`, and `navigation_*` helpers.
- Updated `web.rs`, `android.rs`, and `examples/web-app/index.html` with Fluent content framing, vertical scrolling, `viewport-fit=cover`, dark-scheme styling, and loading/error status fallback.
- Formatted the entire codebase with `cargo fmt --all`.

### Fixed

- **Cross-platform compilation & launch**: Fixed non-Windows `FontTweak` import compile break and clippy error (`clippy::unnecessary_literal_unwrap`); gated `winui::apply_runtime_theme` in `examples/demo.rs` on non-`wasm32`/non-iOS targets (falling back to `winui::apply_theme`) so WebAssembly and iOS Gallery builds compile cleanly; eliminated Windows `0xc0000005` (`STATUS_ACCESS_VIOLATION`) crashes in `detect_platform_capability` by pinning the process-wide WinRT MTA via `CoIncrementMTAUsage()` (never calling `RoUninitialize()`) and caching probe results; updated Android CI to use Temurin JDK 17 and `android-actions/setup-android@v4` with `packages: platform-tools` (avoiding Java 25/Gradle mismatch and the removed `tools` SDK package); improved Windows 7 CRT static linking, OpenGL 2.0+ / `NoGlutinConfigs` / `PainterError` diagnostics, and Mesa/llvmpipe/`wgpu` guidance (including PR #3).
- **Icons & visuals**: Fixed non-Windows `FluentIcon::ChevronLeft` pointing right (`\u{F2AE}` → `\u{F2AA}`); fixed `FluentIconCatalog` mis-mapped Segoe glyphs, scrollbar overlap, and grid width alignment; added selected-tab border and accent indicator to `TabView`; refined egui checkbox inner checkmark sizing; aligned `FluentTextEdit` hint text with margin and added focus underline; used `contrast_foreground` in `PersonPicture`, `InfoBadge`, `SwipeControl`, and `on_accent`; switched `PullToRefresh` to `FluentButton::icon`.
- **Widget bugs**: Fixed `ColorPicker` hex input state persistence, non-ASCII UTF-8 slicing panic, and unmultiplied alpha handling; fixed `PipsPager` loop overflow past 512 items; fixed `NumberBox` overlapping spin-button hitboxes; fixed `InfoBadge` CJK width estimation via galley measurement; removed fixed-height clipping in `capability_surface` and `InfoBar`; fixed `setting_row` hardcoded `width - 370.0` clip box and `settings_footer` overlap; guarded `TeachingTip` and `Toast` tiny-screen clamps and added `TeachingTip` bottom-edge flipping and `Escape` dismissal; guarded `ProgressRing` against `NaN` size/progress; fixed `DemoApp::new` dark-theme gating on Web/iOS.
- **Responsive layout & overflow**: Removed fixed `DropDownButton` widths in `GalleryPageHeader` (eliminating `"Documentati ⌄"` clipping) and enabled wrapping; made `GalleryExample` span full width and constrain inner wrap width; fixed click-stealing `IconButton` inside `GalleryTopicCard` and `GalleryCatalogGrid`; switched Home `Recently visited` and `Favorites` to responsive `GalleryCatalogGrid` and constrained main `ScrollArea` content width; fixed `Manage samples` button ordering in `GallerySettings`; wrapped `MenuBar`, `CommandBar`, and `ColorGuidance` selector; made `CornerRadiusTable`, `TypographyRamp`, `MediaPlayerElement`, `ContentDialog`, `AutoSuggestBox`, `RichEditBox`, `RichTextBlock`, `text_box`, `ValidatedPasswordBox`, `TemperatureConverterControl`, `NavigationView`, `ListBox`, `TitleBar`, and `demo.rs` toolbar responsive; fixed `NavigationGroup` double indentation and added sidebar scrollbar right padding.
- **Documentation & tests**: Fixed all 7 failing doctests (`commands.rs`, `layout.rs`, `motion.rs`, `widgets.rs`), fixed `clippy::useless_vec` in `tests/phase16_tests.rs`, and updated `phase11_tests.rs` chevron assertions per platform.

## [0.1.1] - 2026-09-11

### Added

- Comprehensive remediation and test-driven verification for 118 security, logic, event wiring, layout, and stub defects across the library.
- Interactive fallback and preview surfaces for platform components:
  - `WebView2`: Full interactive browser surface (`show_surface`) with address bar, back/forward/reload buttons, and custom content slots.
  - `CaptureElement`: Viewfinder preview (`show_viewfinder`) with crosshairs, mirror flip toggle, resolution badge, and shutter capture event handling.
  - `MapControl`: Interactive map surface (`show_interactive`) featuring compass, pan/zoom gesture state, zoom in/out controls, and road/aerial/hybrid style selectors.
  - `MediaPlayerElement`: Transport controls with dynamic timecode format (`00:00 / 03:42`), volume slider, mute toggle, and position seeking.
  - `SoundControl`: Audio output device selector, spatial audio toggle, volume slider, and one-click mute synchronization.
  - `StoragePickers`: File open, save as, and folder selection toolbar with active request and filter feedback.
  - `ClipboardControl`: Bidirectional clipboard reader and writer backed by a global mutex-synchronized platform buffer (`get_platform_clipboard` / `set_platform_clipboard`).
  - `ColorPicker`: Real-time `#RRGGBB` hex string input and bidirectional color synchronization.
- Layout and geometry extensions:
  - `RelativePanel`: Complete panel-edge and anchor alignment helpers (`align_top_left`, `align_left_with_panel`, `align_top_with_panel`, `align_right_with_panel`, `align_bottom_with_panel`, `right_of`, `below`, `left_of`, `above`) with non-negative bounds clamping.
  - `Viewbox`: Public re-exports for `Stretch` (`None`, `Fill`, `Uniform`, `UniformToFill`) and `StretchDirection` (`Both`, `UpOnly`, `DownOnly`).
  - `ShapeElement::Ellipse`: 36-point parametric polygon approximation supporting true non-square ellipse rendering.
  - `LineElement`: Added `.horizontal()`, `.vertical()`, and `.points(p1, p2)` custom endpoint geometry.
  - `RadialGradientBrush`: Center point offset configuration (`center_offset`).
  - `AcrylicBrush`: Windows 11 dual-layer luminosity tint composite (`luminosity_tint`).
- Motion and collection enhancements:
  - `ConnectedAnimation`: Source-to-target rect morphing transitions (`show_between`, `show_morph`).
  - `ItemsRepeater`: Viewport virtualization (`show_virtualized`) enabling smooth 60 FPS scrolling over 10,000+ data items without frame drops.
  - `PullToRefresh`: Pull gesture distance tracking, threshold configuration (`pull_threshold`), and refresh trigger state.
  - `SemanticZoom`: View toggling control (`can_change_views`) and header toggle button.
  - `GridView`: Extended selection mode (`GridSelectionMode::Extended`) supporting Shift continuous range selection and Ctrl toggle selection.
- Accessibility and command systems:
  - Windows 11 Fluent focus rings (high-contrast focus indicator rects) across all interactive widgets during Tab keyboard traversal.
  - Keyboard arrow key navigation for `FluentSlider`, `RatingControl`, and `SegmentedControl` (Left/Down decrement, Right/Up increment).
  - `StandardUICommand`: Standard Windows keyboard accelerators (`Ctrl+C`, `Ctrl+V`, `Ctrl+S`, etc.) with automatic keypress detection (`execute_with`).
  - `MenuItem`: Radio group mutual exclusion (`radio_group`) with bullet glyph rendering.
  - `DropDownButton`: External visibility state binding via `show_mut`.

### Changed

- Bumped crate version to `0.1.1`.
- Enforced minimum ergonomic touch target sizes of at least 32x32px for `FluentCheckBox` and `FluentRadioButton`, and at least 24x24px for `TabView` close buttons.
- Upgraded `InfoBadgeKind::Attention` text color to high-contrast dark text, boosting the contrast ratio from 1.6:1 to >9:1 to fully comply with WCAG AA standards.
- Repositioned `CommandBarFlyout` to anchor precisely 4px below triggering target rects rather than popping up in the center of the screen.
- Enhanced `SplitView` Overlay drawer mode with background click-blocking modal scrim and elevated `egui::Area` rendering.
- Updated user documentation attribution note to `gemini3.8flash`.

### Fixed

- **Security & Stability (SEC-01 ~ SEC-14)**:
  - Sanitized screenshot file paths against path traversal and disallowed executable extensions (`SEC-01`).
  - Implemented 64MB file size limits and safe path validation on `WINDIR` font loading (`SEC-02`).
  - Implemented safety bounds on unbounded memory allocations: `PipsPager` (512 items), `RichEditBox` (512 rows), `FluentTextEdit` (4096 masked chars) (`SEC-03`).
  - Added 8KB expression length limit to the arithmetic evaluator (`SEC-04`).
  - Fixed unbounded style cache growth and memory leak (`SEC-05`).
  - Eliminated NaN poisoning and infinite coordinate cascades across all sliders, progress indicators, elevation shadows, and brushes (`SEC-07` ~ `SEC-09`).
  - Fixed COM `RoInitialize` leak in native platform adapters (`SEC-12`).
- **Interaction Logic (BUG-01 ~ BUG-18)**:
  - Decoupled hover and click states on `RatingControl`, preventing unintended rating mutations during mouseover (`BUG-01`).
  - Fixed panics on inverted ranges (`100.0..=0.0`) in `FluentSlider` and `NumberBox` (`BUG-02`).
  - Fixed month-end date clamping in `CalendarDatePicker` when switching between 28-, 30-, and 31-day months (`BUG-05`).
- **Event Wiring (WIRE-01 ~ WIRE-22)**:
  - Implemented `mark_changed()` event bubbling across all composite containers (`SplitView`, `TabView`, `TitleBar`, `SettingsCard`, `AnnotatedImage`) (`WIRE-09`).
  - Fully wired `StoragePickerRequest` filters, default extensions, and path tracking responses (`WIRE-01`).
- **Layout & Visuals (UI-A01 ~ UI-E04)**:
  - Eliminated inverted `Rect` construction crashes across all panels and widgets using `.max(0.0)` sizing.
  - Replaced clip rect overrides with parent intersection (`rect.intersect(ui.clip_rect())`).
  - Enabled multi-line text wrapping on section cards, teaching tips, dialog bodies, setting rows, and headers.
  - Fixed UTF-8 multi-byte string slicing crash in `TabView` compact width mode.
  - Fixed theme accent color loss during dark/light theme switching in the Gallery demo.

## [0.1.0] - 2026-07-20

### Added

- WinUI 3 inspired light and dark themes for egui/eframe.
- Reusable Fluent controls, layouts, Gallery composition and motion APIs.
- High-level `FluentUi` and `WinUiExt` composition API.
- Default Glow Demo backend plus optional WGPU and backend-free library builds.
- Runtime-fallback Mica, Acrylic, Tabbed and Aero backdrop integration.
- Optional `windows-platform` capability adapters.
- Complete Gallery example covering 105 controls and 125 visible pages.
- Embedded Segoe Fluent icon catalog and design guidance components.
- Public API documentation with compile-tested `# Examples` sections.
- WebGL 2 startup helpers and browser Gallery entry points for WebAssembly.
- Android NativeActivity and GameActivity startup helpers and example entry point.
- Linux X11/Wayland, iOS WGPU/Metal and legacy Windows compile profiles.
- Embedded MIT-licensed Fluent System Icons fallback for non-Windows platforms.
- Cross-platform CI compile matrix for Windows, Linux, Web, Android and iOS.
- Manual GitHub Actions release builds with downloadable desktop, WebAssembly,
  Android NativeActivity library and unsigned iOS artifacts.
- Target-gated compile tests for the native, Web and Android startup APIs.
- Stable GitHub Release publishing for every manually built Demo artifact.
- An installable, debug-signed Android 7+ NativeActivity APK and a browser-ready
  WebAssembly ZIP in the manual release workflow.
