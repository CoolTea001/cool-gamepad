# cool-gamepad on Rune（实验分支）

这是 `feat/rune-ui` 分支的原生 UI 重构：用 [Rune](https://github.com/anomalyco/rune) 的
GPU 自绘 UI 替代 Tauri 配置窗口（Vue + Nuxt UI + Tailwind）。旧的 Tauri 实现仍保留在
`apps/desktop/`，方便对照或回退。

> Rune 目前是 pre-release，本分支把依赖 pin 在
> `2fbe6db99d490d002dae88cc78bf83777e64635a`（`dev` 分支的一个固定 rev）。
> 升级 Rune 时请整体更新这个 rev。

## 运行

```bash
# 从仓库根目录
cargo run -p cool-gamepad-rune

# 登录自启那样只进托盘，不打开窗口
cargo run -p cool-gamepad-rune -- --hidden

# 后端状态机测试（从 Tauri build 原样搬过来的 state_flow）
cargo test -p cool-gamepad-rune
```

Rune 仓库 pin 了 Rust 1.99.1；本分支用 rustc 1.100.1 构建通过。构建时间比 Tauri 版长，
首次需要拉取 `anomalyco/rune` 的 git 依赖。

## 截图（Rune 实际渲染，headless 生成）

### 输入映射

![Rune 输入映射页](../../docs/rune/mappings.png)

### 输入检测

![Rune 输入检测页](../../docs/rune/input.png)

### 模拟手柄

![Rune 模拟手柄页](../../docs/rune/test.png)

### 捕获向导（选择输出）

![Rune 捕获向导](../../docs/rune/wizard-target.png)

### 设置

![Rune 设置页](../../docs/rune/settings.png)

这些图由 Rune 自己的 headless 渲染器生成，不是浏览器截图。常用命令：

```bash
# 映射 / 设置 / 向导：单帧 snapshot 即可
cargo run -p cool-gamepad-rune -- --scene demo --snap docs/rune/mappings.png --size 1060x640
cargo run -p cool-gamepad-rune -- --scene settings-demo --snap docs/rune/settings.png --size 1060x640
cargo run -p cool-gamepad-rune -- --scene wizard-target --snap docs/rune/wizard-target.png --size 1060x640

# 手柄控制器的 SVG 通过 ImageCache 异步解码；这两个页面等几十帧再取最后一帧
cargo run -p cool-gamepad-rune -- --scene input-demo --frames 36 --out .build-tmp/input --size 1060x640
cargo run -p cool-gamepad-rune -- --scene test-demo  --frames 36 --out .build-tmp/test  --size 1060x640

# 场景列表
cargo run -p cool-gamepad-rune -- --list-scenes
```

可用场景：`mappings`、`input`、`test`、`settings`、`demo`、`input-demo`、`test-demo`、
`wizard`、`wizard-target`、`settings-demo`。demo 场景只改内存状态，不写用户配置。

## 已接上的能力

- 四个页面：输入检测、输入映射、模拟手柄、设置；侧边栏导航与映射开关。
- 映射列表：删除、清空（3.2 秒内二次确认）、三条快捷预设的添加 / 移除。
- 捕获向导：真实 `AppState` 捕获（手柄按钮组合、右摇杆 / LT / RT、快速目标、手动选键、
  键盘逐键捕获、按住手势切换）。逻辑仍在 `AppState`，这里只负责视图状态。
- 模拟手柄：手柄示意图、指针拖动摇杆、按钮按下 / 松开、扳机、键盘快捷键
  （`J K L ;`、`Q E`、方向键、`W S`、`Enter`、`Backspace`、`C`）、引擎输出记录和命中映射。
- 设置：登录自启、配置文件路径、关闭窗口、退出应用、按住切换手势。
- 桌面壳：托盘图标与动态菜单、单实例、隐藏启动（`--hidden`）、`--selftest` /
  `--version` / `--help`、macOS 隐藏 Dock 图标、关闭窗口后常驻并释放 GPU。
- 键盘 `on_key_capture` / `on_key_up_capture` 接管模拟手柄快捷键；向导在目标步优先捕获。
- 核心逻辑 `crates/core` 完全没改；`state.rs` / `controller.rs` / `injector.rs` /
  `config_store.rs` 基本原样复制，仅去掉 Tauri 依赖。

## 目录

| 文件 | 内容 |
|---|---|
| `src/main.rs` | CLI 诊断、单实例、控制器线程、Rune App 装配 |
| `src/state.rs` … | 从 Tauri 版搬来的 `AppState`、`Shared`、控制器、注入器、配置存储 |
| `src/shell.rs` | `Tray` 菜单、托盘事件和窗口动作 |
| `src/ui/mod.rs` | `Cool` 应用状态、四个页面、捕获向导、toast、场景 |
| `src/ui/controller.rs` | 手柄示意图（沿用原 SVG，叠加可交互热区与移动摇杆帽） |
| `src/ui/theme.rs` / `widgets.rs` / `labels.rs` | 配色与文字样式、基础控件、中文标签 |
| `src/icons.rs` | 从现有 lucide 依赖生成的图标常量 |
| `assets/controller.svg` | 从原 Vue 组件导出的静态手柄底图 |
| `assets/` 其余 | 品牌图标、托盘图标 |

## 与 Tauri 版的差异 / 当前缺口

- **macOS 自启不带 `--hidden`**：Rune 的 `LoginItemOptions::arg` 在 macOS 被忽略
  （`SMAppService` 不接受启动参数）。Windows / Linux 的登录自启会带 `--hidden`；
  macOS 要用 LaunchAgent plist 才能保持“只进托盘”，本分支尚未接。
- **未实现的界面能力**：引擎输出面板少了“复制输出记录”按钮（原版写入剪贴板）；
  以及 `< 900px` 的响应式布局（Rune 窗口最小宽度 900）。其余基本对齐。
- **平台验证**：只在 macOS 上构建、跑过 headless 截图和 headless 输入脚本；Windows /
  Linux 未实机运行。Rune 自己的托盘、单实例、登录项和 Wayland 行为还需要逐项回归。
- **Rune 新版本尚未稳定**：pin 的 rev 之后 API 可能变化，升级要同步改代码。
- **窗口关闭语义**：Rune 版关窗是隐藏窗口并释放 GPU（`release_gpu_when_closed`），
  不是 Tauri 那种销毁 WebView；进程、托盘和映射仍在。`on_close` 会取消捕获并断开模拟手柄。
- **工作目录**：Rune 的 `App::init` 闭包由 `main` 传 `AppHandle` 给 `Cool`，托盘在
  `setup` 里安装，因此 `--hidden` / 无窗口启动也能出现托盘。

## 设计手法

- `Cool` 是 UI 状态（当前页、向导、toast、`clear_armed_at`、模拟键按住集合等），
  `AppState` 仍是唯一的数据源。`view(s: &Cool, cx)` 每帧读取 `SharedSnapshot` 构建 `El`。
- 控制器线程照旧修改 `Shared`；`SharedState::with` 在修改后 bump 一个 `revision` 并调用
  Waker（限 30ms 一次），`ui::poll` 发现 revision 变化就请求重建。
- 页面里的所有按钮都是 `El::on_press`；模拟手柄按钮与摇杆用 `El::on_drag`
  区分 `Phase::Down` / `Up`，因此按住和松开走的是真实 `sim_button` / `sim_stick`。
- 全部文字/图标用 Rune 的矢量/文本绘制：没有 WebView、Chromium、HTML、CSS 或 JS。
  `docs/rune/*.png` 就是这张原生管线渲染出来的 2x 图。
