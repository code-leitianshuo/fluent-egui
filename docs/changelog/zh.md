# fluent-egui 更新日志

本文件记录该项目所有值得关注的变更。

本文档格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，
项目遵循[语义化版本](https://semver.org/lang/zh-CN/spec/v2.0.0.html)。

**其他语言：** [English](CHANGELOG.md) | [中文](CHANGELOG_zh.md)

## [未发布]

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
