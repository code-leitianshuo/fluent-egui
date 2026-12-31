# fluent-egui 更新日志

本文件记录该项目所有值得关注的变更。

本文档格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，
项目遵循[语义化版本](https://semver.org/lang/zh-CN/spec/v2.0.0.html)。

**其他语言：** [English](CHANGELOG.md) | [中文](CHANGELOG_zh.md)

## [未发布]

## [0.1.2] - 2026-12-31

### 新增

- 新增 `FluentIconEntry::display_glyph(&self) -> char` 及 927 条跨平台图标码点映射表（`src/winui/icon_catalog_map.rs`），确保 Segoe Fluent/MDL2 图标在非 Windows 平台通过 `FluentSystemIcons-CrossPlatform.ttf` 显示准确字形。
- 内置思源黑体 `NotoSansSC-Medium`（SIL Open Font License，`src/assets/NOTO_SANS_SC_OFL.txt`），同时注册为比例字体与等宽字体的中文回退字体。
- 在 Gallery Demo（`examples/demo.rs`）中支持窄窗口（`< 720px`）自动将侧边栏收起为可切换抽屉菜单。
- 扩展 GitHub Actions `quality` 任务矩阵，同时在 `windows-latest` 与 `ubuntu-latest` 上执行格式、clippy、单元/集成测试、doctest 与文档构建检查。
- 新增回归单元测试，覆盖 `contrast_foreground`、非有限 `material_opacity`、跨平台图标目录映射、`ColorPicker` alpha/非 ASCII 安全性、`PipsPager` 512 项上限、`InfoBadge` CJK 宽度测量以及 `GalleryExample` 满宽行为。

### 变更

- 将 Crate 版本号升级至 `0.1.2`（Android Demo 同步升级至 `versionCode 3`、`versionName "0.1.2"`）。
- `ThemeConfig::material_opacity` 在非 Windows 平台默认调整为 `1.0`（Windows 保持 `0.70`），并在未启用背景材质或非 Windows 非 Acrylic 模式下保持 `nav_bg` 不透明，消除浅色模式 `#DEDEDE` 发灰问题。
- 在非 Windows 平台默认关闭窗口透明与 4x MSAA（避免 Linux X11/Xvfb/软件 GL 触发 `NoGlutinConfigs(BadConfig)` 崩溃），仅在原生背景实际生效时使用透明清屏色，否则使用不透明 `app_bg`。
- 使用 `OnceLock` 缓存解压后的内嵌字体，并在 `sync_window_backdrop` 中跨平台同步窗口深浅主题。
- 为 `FluentButton`、`DropDownButton`、`SplitButton`、`ToggleSwitch`、`SegmentedControl`、垂直 `FluentSlider`、`FlyoutButton`、`SettingsNavigationRow`、`SettingsChoiceRow`、`SettingsExpander`、`TriStateCheckBox`、`FluentCheckBox`、`FluentRadioButton`、`ProgressRing`、`InfoBar` 及 `navigation_*` 辅助函数补齐焦点指示环、禁用/按下态、省略号截断、宽度钳位与 `WidgetInfo` 无障碍信息。
- 优化 `examples/web.rs`、`examples/android.rs` 与 `examples/web-app/index.html`：统一 Fluent 内容容器与垂直滚动，补充 `viewport-fit=cover`、深色模式样式与加载/错误状态提示。
- 使用 `cargo fmt --all` 统一全库代码格式。

### 修复

- **跨平台编译与启动**：修复非 Windows 下 `FontTweak` 导入编译错误与 `clippy::unnecessary_literal_unwrap`；在 `examples/demo.rs` 中按平台隔离 `winui::apply_runtime_theme`（在 `wasm32` 与 iOS 上回退为 `winui::apply_theme`）以修复 WebAssembly 与 iOS Gallery 编译失败；在 `detect_platform_capability` 中改用 `CoIncrementMTAUsage()` 固定进程级 WinRT MTA（不再调用 `RoUninitialize()`）并缓存探测结果，消除 Windows `windows-core` `FactoryCache` 指针悬空导致的 `0xc0000005`（`STATUS_ACCESS_VIOLATION`）崩溃；将 Android 构建改为使用 Temurin JDK 17 及 `android-actions/setup-android@v4`（`packages: platform-tools`），规避 Java 25/Gradle 不兼容与已下线的 `tools` 包；完善 Windows 7 CRT 静态链接、OpenGL 2.0+ / `NoGlutinConfigs` / `PainterError` 错误诊断与 Mesa/llvmpipe/`wgpu` 部署指引（含 PR #3）。
- **图标与视觉**：修复非 Windows 下 `FluentIcon::ChevronLeft` 误指右箭头（`\u{F2AE}` → `\u{F2AA}`）；修复 `FluentIconCatalog` 码点错位、滚动条重叠与网格宽度对齐；为 `TabView` 选中标签增加边框与底部强调指示条；优化 egui 原生复选框内部对勾尺寸；对齐 `FluentTextEdit` 占位文本与边距并补充聚焦底线；在 `PersonPicture`、`InfoBadge`、`SwipeControl` 及 `on_accent` 上统一使用 `contrast_foreground`；`PullToRefresh` 改用 `FluentButton::icon`。
- **组件缺陷**：修复 `ColorPicker` hex 输入状态丢失、非 ASCII UTF-8 切片 panic 与预乘 alpha 破坏问题；修复 `PipsPager` 超过 512 项时的循环越界；修复 `NumberBox` 增减按钮热区重叠；修复 `InfoBadge` 使用字符数估算导致的 CJK 截断；移除 `capability_surface` 和 `InfoBar` 的固定高度裁剪；修复 `setting_row` 硬编码 `width - 370.0` 裁剪与 `settings_footer` 重叠；修复 `TeachingTip` 与 `Toast` 小屏钳位问题并为 `TeachingTip` 增加底边自动上翻与 `Escape` 关闭；防护 `ProgressRing` 的 `NaN` 尺寸与进度；修复 `DemoApp::new` 在 Web/iOS 下跳过深色主题应用的问题。
- **响应式布局与溢出**：移除 `GalleryPageHeader` 中 `DropDownButton` 固定宽度（消除 `"Documentati ⌄"` 截断）并支持换行；让 `GalleryExample` 撑满可用宽度并限制内部换行宽度；移除 `GalleryTopicCard` 与 `GalleryCatalogGrid` 内部抢占点击的 `IconButton` 并补齐悬浮态；首页 `Recently visited` 与 `Favorites` 改用响应式 `GalleryCatalogGrid` 并约束主 `ScrollArea` 内容最大宽度；修正 `GallerySettings` 中 `Manage samples` 按钮顺序并右对齐；让 `MenuBar`、`CommandBar` 与 `ColorGuidance` 选择栏自动换行；优化 `CornerRadiusTable`、`TypographyRamp`、`MediaPlayerElement`、`ContentDialog`、`AutoSuggestBox`、`RichEditBox`、`RichTextBlock`、`text_box`、`ValidatedPasswordBox`、`TemperatureConverterControl`、`NavigationView`、`ListBox`、`TitleBar` 与 Demo 工具栏的窄屏适配；消除 `NavigationGroup` 双重缩进并增加侧边栏滚动条右侧留白。
- **文档与测试**：修复 `commands.rs`、`layout.rs`、`motion.rs`、`widgets.rs` 中全部 7 个失败的 doctest；修复 `tests/phase16_tests.rs` 既有的 `clippy::useless_vec`；按平台更新 `tests/phase11_tests.rs` 箭头字形断言。

## [0.1.1] - 2026-09-11

### 新增

- 全库系统性完成 118 项缺陷（安全漏洞、逻辑 Bug、事件链路断联、排版倒置溢出与空壳组件）的彻底修复与测试闭环。
- 原生平台组件提供完整的交互式回退与预览视口：
  - `WebView2`：实现带网址输入栏、前进/后退/刷新控制条及内容插槽的交互浏览器视口（`show_surface`）。
  - `CaptureElement`：实现包含准星、镜像切换、分辨率角标及拍照事件响应的摄像头取景器（`show_viewfinder`）。
  - `MapControl`：实现含罗盘、平移/缩放手势、放大/缩小控制与道路/卫星/航拍图层切换的交互地图（`show_interactive`）。
  - `MediaPlayerElement`：实现时间码动态格式化显示（`00:00 / 03:42`）、音量滑块、一键静音互锁及进度拖拽寻道。
  - `SoundControl`：实现音频输出设备端点选择、空间音频开关、音量调节滑块与静音状态双向联动。
  - `StoragePickers`：实现打开文件、另存为、选择文件夹完整操作工具栏及生效文件过滤器展示。
  - `ClipboardControl`：引入受全局互斥锁保护的平台缓冲区，实现跨平台双向剪贴板读写与同步（`get_platform_clipboard` / `set_platform_clipboard`）。
  - `ColorPicker`：支持实时 `#RRGGBB` 十六进制文本输入与取色板双向色彩同步。
- 布局与几何渲染增强：
  - `RelativePanel`：实现完整的面板边缘对齐与锚点相对排列辅助方法（`align_top_left`、`align_left_with_panel`、`align_top_with_panel`、`align_right_with_panel`、`align_bottom_with_panel`、`right_of`、`below`、`left_of`、`above`），并增加非负尺寸钳位保护。
  - `Viewbox`：公开导出 `Stretch`（`None`, `Fill`, `Uniform`, `UniformToFill`）与 `StretchDirection`（`Both`, `UpOnly`, `DownOnly`）伸缩枚举。
  - `ShapeElement::Ellipse`：引入 36 点参数化三角多边形逼近算法，支持任意长宽比的真实非正方形椭圆渲染。
  - `LineElement`：新增 `.horizontal()`、`.vertical()` 与 `.points(p1, p2)` 自定义端点线段几何。
  - `RadialGradientBrush`：支持中心点偏移配置（`center_offset`）。
  - `AcrylicBrush`：支持 Windows 11 双层高光提亮复合层（`luminosity_tint`）。
- 动效过渡与集合控件增强：
  - `ConnectedAnimation`：实现起始矩形与目标矩形之间的平滑形变动效（`show_between`, `show_morph`）。
  - `ItemsRepeater`：实现滚动视口虚拟化渲染（`show_virtualized`），从容承载 10,000+ 数据项并维持 60 FPS 流畅帧率。
  - `PullToRefresh`：支持下拉手势距离追踪、触发阈值配置（`pull_threshold`）与刷新状态反馈。
  - `SemanticZoom`：支持主次视图切换控制（`can_change_views`）与标题栏切换按钮。
  - `GridView`：扩展多选模式（`GridSelectionMode::Extended`），支持 Shift 连续区间选择与 Ctrl 反选切换。
- 无障碍与指令系统：
  - 为所有标准交互控件接入 Windows 11 Fluent 风格的 Focus Ring（高亮内嵌描边焦点指示环），完整支持 Tab 键盘遍历。
  - 为 `FluentSlider`、`RatingControl`、`SegmentedControl` 接入键盘方向键导航（Left/Down 减值，Right/Up 增值）。
  - `StandardUICommand`：预置标准 Windows 快捷键（`Ctrl+C`, `Ctrl+V`, `Ctrl+S` 等）并在敲击时自动触发执行（`execute_with`）。
  - `MenuItem`：支持单选按钮组互斥逻辑（`radio_group`）与圆点字形渲染。
  - `DropDownButton`：支持外部可见状态绑定（`show_mut`）。

### 变更

- 将 Crate 版本号升级至 `0.1.1`。
- 强制保证 `FluentCheckBox` 与 `FluentRadioButton` 最小触控热区不低于 32x32px，`TabView` 关闭按钮热区不低于 24x24px。
- 将 `InfoBadgeKind::Attention` 警告文本改为高对比度深色文字，对比度由 1.6:1 跃升至 >9:1，完全满足 WCAG AA 无障碍标准。
- `CommandBarFlyout` 弹出位置由屏幕中央居中改为精准锚定在触发源正下方 4px。
- `SplitView` 的 Overlay 抽屉模式增加半透明背景遮罩，并提升至 `egui::Area` 前景层，杜绝点击穿透背景。
- 更新用户文档中的辅助开发工具标识为 `gemini3.8flash`。

### 修复

- **安全防御与稳定性 (SEC-01 ~ SEC-14)**：
  - 清洗截图保存路径，杜绝路径穿越（`..`）与非安全格式文件写（`SEC-01`）。
  - 限制 `WINDIR` 字体读取大小上限为 64MB，防御大文件内存耗尽（`SEC-02`）。
  - 对无界内存分配设置安全上限：`PipsPager`（512 项）、`RichEditBox`（512 行）、`FluentTextEdit`（4096 字符）（`SEC-03`）。
  - 表达式计算器限制 8KB 字符串长度与 64 层递归深度（`SEC-04`）。
  - 修复主题样式缓存无界膨胀导致的内存泄漏（`SEC-05`）。
  - 全面消除全库滑块、进度环、阴影及画刷的 NaN 毒化与无穷大坐标扩散隐患（`SEC-07` ~ `SEC-09`）。
  - 修复原生适配器中重复初始化 COM `RoInitialize` 导致的资源泄漏（`SEC-12`）。
- **业务交互逻辑 (BUG-01 ~ BUG-18)**：
  - 解耦 `RatingControl` 的悬停与点击状态，杜绝鼠标滑过意外修改数值（`BUG-01`）。
  - 修复 `FluentSlider` 与 `NumberBox` 在反向区间（`100.0..=0.0`）下的调试 panic 崩溃（`BUG-02`）。
  - 修复 `CalendarDatePicker` 跨月切换时 31 号未对齐 28/30 天导致的状态异常（`BUG-05`）。
- **链路接线与事件冒泡 (WIRE-01 ~ WIRE-22)**：
  - 全面落实 `SplitView`、`TabView`、`TitleBar`、`SettingsCard`、`AnnotatedImage` 等复合容器的 `mark_changed()` 向上冒泡机制（`WIRE-09`）。
  - 激活 `StoragePickerRequest` 全部文件扩展名过滤器与路径追踪返回（`WIRE-01`）。
- **布局排版与视觉缺陷 (UI-A01 ~ UI-E04)**：
  - 全量控件与容器引入 `.max(0.0)` 尺寸防御，彻底消除倒置 `Rect` 崩溃。
  - 修复剪裁矩形直接覆盖父级的问题，统一与父级视口求交（`rect.intersect(ui.clip_rect())`）。
  - 为分段卡片、提示气泡、对话框正文、设置行及标题启用多行自动折行。
  - 修复 `TabView` 紧凑模式下多字节 UTF-8 字符串切片导致的崩溃。
  - 修复 Gallery Demo 深浅色主题切换时用户 Accent Color 丢失的问题。

## [0.1.0] - 2026-07-20

### 新增

- 为 egui/eframe 提供受 WinUI 3 启发的浅色和深色主题。
- 可复用的 Fluent 控件、布局、Gallery 页面组合及动效 API。
- 高层级的 `FluentUi` 和 `WinUiExt` 页面组合 API。
- 默认使用 Glow 的演示程序后端，并支持可选的 WGPU 后端及不依赖后端的库构建。
- 集成 Mica、Acrylic、Tabbed 和 Aero 背景材质，并支持运行时回退。
- 可选的 `windows-platform` 平台能力适配器。
- 完整的 Gallery 示例，涵盖 105 个控件和 125 个可见页面。
- 内置 Segoe Fluent 图标目录和设计指导组件。
- 公共 API 文档，包含经过编译测试的 `# Examples` 示例章节。
- 面向 WebAssembly 的 WebGL 2 启动辅助函数和浏览器版 Gallery 入口。
- Android NativeActivity 与 GameActivity 启动辅助函数及示例入口。
- Linux X11/Wayland、iOS WGPU/Metal 和旧版 Windows 编译配置。
- 为非 Windows 平台内置采用 MIT 许可证的 Fluent System Icons 后备字体。
- 覆盖 Windows、Linux、Web、Android 和 iOS 的跨平台 CI 编译矩阵。
- 通过手动触发 GitHub Actions 构建发行版，提供可下载的桌面程序、WebAssembly、
  Android NativeActivity 库和未签名 iOS 构件。
- 针对原生平台、Web 和 Android 启动 API 的目标平台条件编译测试。
- 每次手动构建 Demo 构件时发布稳定的 GitHub Release。
- 在手动发布工作流中提供可直接安装、使用调试密钥签名的 Android 7+ NativeActivity APK，
  以及可直接在浏览器中部署的 WebAssembly ZIP 包。
