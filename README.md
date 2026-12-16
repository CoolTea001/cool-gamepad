# cool-gamepad

把 Windows 手柄按键映射成键盘和鼠标。当前版本 **v0.5.0**，已重构为两个进程：

| 程序 | 角色 |
|---|---|
| `cool-gamepad-daemon.exe` | **常驻后台**：SDL3 监听手柄、执行映射、注入键鼠、保存配置、开机自启。没有界面、没有 WebView，也不需要打开配置窗口。 |
| `cool-gamepad.exe` | **按需打开的配置窗口**：Tauri 2 + Vue 3 + Vite + TypeScript + Nuxt UI + Tailwind CSS。通过本机 IPC 读写 daemon 的状态；关闭窗口即退出，不参与映射。 |

这样「后台占用小」和「配置界面好看」互不拖累：后台进程只有 Rust + SDL3 + 注入代码，Tauri/WebView 只在配置时存在。

![Mappings](docs/mapping.png)

> 输入映射页（界面截图，映射处于暂停状态）；输入检测页和捕获向导见下方。

## 功能

- 手柄按键 / 组合键 → 键盘键 / 组合键（最多 8 个键，按住保持，松开逆序释放）
- 右摇杆 → 鼠标移动；LT / RT → 滚轮向下 / 向上
- 鼠标左 / 右 / 中键输出
- 快捷预设：Right stick → mouse、LT → wheel down、RT → wheel up
- 两步捕获向导：
  - 第一步从手柄捕获按键或组合，或直接选择 Right Stick / LT / RT；
  - 第二步自动捕获键盘按键（Ctrl + K 等组合支持，Esc 也可绑定），也可用鼠标 / 滚轮 / 常用键快捷按钮或手动选键器；
  - 键盘或鼠标的常见键，浏览器或系统保留的快捷键可能捕获不到，此时使用手动选键器。
- 长按 2 秒切换映射：可设置一个手柄按键 / 组合，按住 2 秒开 / 关映射；映射关闭时仍可触发。
- 实时输入检测页面：手柄示意图、按键状态、扳机行程、事件日志。
- daemon 开机自启（配置窗口不会自启）；Windows 下使用当前用户的 `HKCU\...\Run`，启用时同时清理旧版 `CoolGamepad` 自启项。
- 旧版 v1 `mappings.txt` 自动导入为 v2 `mappings.json`（输出键从 Windows VK 迁移为平台无关的 W3C `KeyboardEvent.code` 名称）。
- 单实例 daemon + 本地 IPC；关闭或崩溃的配置窗口不会卡住映射：捕获模式有 8 秒租约，超时自动恢复映射并释放按键。

已移除（旧版功能）：透明常驻 HUD / 点击穿透、全局热键、窗口位置持久化、系统托盘。旧实现归档在 [`legacy/egui-0.4/`](legacy/egui-0.4/)，便于对照；它不参与构建。

## 快速开始（Windows）

需要：

- Windows 10 / 11 x64，已安装 WebView2 Runtime（Windows 11 默认已有）
- **Rust 1.92+**（项目 `rust-version = "1.92"`；Tauri 2.13 的要求）
- MSVC Build Tools（C++ 工具链）
- CMake（SDL3 从源码编译，可用 `python -m pip install cmake`）
- **Node.js 22+ 与 pnpm 11+**（构建 `crates/gui/web` 下的 Vue 前端需要；最终用户运行时不参与）

```powershell
python -m pip install cmake   # 只需一次
.\build.ps1                   # 编译 daemon 和配置窗口
```

如果系统策略禁止运行本地脚本，使用：

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

产物：

```
target\release\cool-gamepad-daemon.exe
target\release\cool-gamepad.exe
```

也可以分别执行 `pnpm --dir crates/gui/web build` 和 `cargo build --release`；`build.ps1` 会顺序构建前端与 Rust，并额外处理沙箱环境把产物打成 Low 完整性标签的问题（Low 进程的 `SendInput` 会被 Windows UIPI 拦下）。

### 运行

先启动常驻 daemon，再打开配置窗口：

```powershell
.\target\release\cool-gamepad-daemon.exe
.\target\release\cool-gamepad.exe
```

直接运行 `cool-gamepad.exe` 时，如果 daemon 未运行，配置窗口会尝试自动拉起它。启用「设置 → 登录时自动启动」或运行：

```powershell
.\target\release\cool-gamepad-daemon.exe --install-autostart
```

之后每次登录只启动 daemon；配置窗口从开始菜单 / 快捷方式 / `cool-gamepad.exe` 按需打开。关闭配置窗口后 daemon 继续运行。

### 开发模式（热更新）

改 Vue 界面时不需要每次 `.\build.ps1` 打包再启动 exe：

```powershell
pnpm dev
```

- 根目录的 `package.json` 提供这个 `dev` 脚本；`tools/dev.mjs` 会切换到 `crates/gui` 调用 Tauri CLI（Tauri 从当前目录查找 `tauri.conf.json`）。
- Windows 上 `tools/dev.mjs` 会把 `target\debug` 的完整性级别设为 Medium。工作区继承了 Low 标签时，debug 版 `cool-gamepad.exe` 也会继承 Low，导致它无法在 `%LOCALAPPDATA%` 下初始化 WebView2，启动时 panic `0x800700AA` / `0x8000FFFF`；这一步与 `build.ps1` 对 release 产物的处理相同，并让之后的增量重编译继续继承 Medium。
- 启动前会在 `crates/gui/web` 执行 `pnpm install`（Tauri CLI 是该项目的 devDependency），然后启动 Vite dev server（`http://127.0.0.1:5173`）和一个加载该地址的 debug 版 Tauri 窗口。
- 修改 `crates/gui/web/src` 下的 Vue / TypeScript / CSS 会由 Vite 原地热更新，通常不用重启窗口；修改 `crates/gui/src` 下的 Rust 会增量重编译并自动重启窗口。
- 这个流程只构建 GUI，不打包 release exe。daemon 仍是独立的常驻进程：窗口会连接已运行的 daemon；没有时自动拉起 `target\debug` 或 `target\release` 下的 `cool-gamepad-daemon.exe`。因此首次使用前至少构建过一次 daemon（例如先运行一次 `.\build.ps1`）。
- 没有手柄时，可以先退出已有 daemon（`.\target\release\cool-gamepad-daemon.exe --quit`），再用 `.\target\release\cool-gamepad-daemon.exe --demo` 启动合成手柄 daemon 来调试输入检测页和捕获向导。
- 不要用普通浏览器直接打开 5173 代替这个窗口：页面依赖 Tauri 注入的 `invoke` 桥接，普通浏览器会显示离线遮罩。

### daemon 命令行

| 参数 | 作用 |
|---|---|
| （无） | 正常启动：SDL3 监听、映射、IPC |
| `--demo` | 用合成手柄输入驱动 daemon，方便没有手柄时调试 UI |
| `--selftest` | 运行核心自检和 SDL 信息检查，输出到临时目录的 `cool-gamepad-daemon-selftest.txt` |
| `--install-autostart` / `--remove-autostart` | 安装 / 移除登录自启 |
| `--status` | 打印正在运行的 daemon 的状态 JSON |
| `--quit` | 请求正在运行的 daemon 退出 |
| `--version` / `--help` | 版本 / 帮助 |

## 配置与文件

配置由 daemon 持有，保存在：

- `%APPDATA%\cool-gamepad\mappings.json`
- 不可写时回退到 daemon 可执行文件同目录
- 优先检查 `%APPDATA%\cool-gamepad\mappings.txt`（v1）并自动迁移

v2 格式：

```json
{
  "version": 2,
  "enabled": true,
  "toggle_combo": 48,
  "bindings": [
    {
      "source": { "type": "buttons", "mask": 4096 },
      "target": { "type": "keys", "keys": ["Space"] }
    },
    {
      "source": { "type": "right_stick" },
      "target": { "type": "mouse_move" }
    },
    {
      "source": { "type": "lt" },
      "target": { "type": "wheel_down" }
    }
  ]
}
```

- `source.type`: `buttons`（带 `mask`）、`right_stick`、`lt`、`rt`
- `target.type`: `keys`（`keys` 为 W3C `KeyboardEvent.code` 字符串数组）、`mouse_move`、`wheel_up`、`wheel_down`、`mouse`（`button`: `left` / `right` / `middle`）
- 同一个 source 重复设置会替换旧输出
- 目前 daemon 不会监视手改文件；编辑 `mappings.json` 后需要重启 daemon（或在窗口内修改，会即时生效并落盘）

## 映射规则

- **组合键**：手柄组合内所有按键都按住才触发；任意一个松开即释放；键盘组合按按下顺序发送，松开时倒序释放。
- **按住即持续**：键盘键 / 鼠标键在按住手柄按键期间保持按下，不自动连发。
- **右摇杆**：16% 径向死区 + 轻微加速曲线，满杆约 1400 px/s，按时间积分。
- **LT / RT**：模拟量超过 40% 后按深度变速滚动，约 6–36 格/秒；LT 向下、RT 向上。
- **长按切换**：组合满 2 秒触发一次，触发后必须松开才能再次触发；启动时已按住的组合会被忽略。
- **安全释放**：进入捕获、修改 / 删除映射、暂停映射、手柄断开、daemon 退出时都会释放已按下的键。
- 键盘注入使用扫描码 + `SendInput`；按键引用计数避免两个映射抢同一个键。
- 只使用第一个枚举到的手柄（与旧版一致）。
- 带反作弊 / 内核级输入过滤的游戏，或者以管理员身份运行的游戏，可能拒绝或看不到注入；后者需要同权限 / 更高权限运行 daemon。

## 架构

```
                        本地 IPC：Windows 命名管道 \\.\pipe\cool-gamepad-daemon
 ┌────────────────────┐   JSON 请求：snapshot / set_* / start_capture / finish_binding ...   ┌──────────────────────────────┐
 │ cool-gamepad.exe    │◄────────────────────────────────────────────────────────────────────►│ cool-gamepad-daemon.exe       │
 │ Tauri 2 + WebView2  │   配置窗口按需启动、关闭即退出                                         │ SDL3 手柄读取 + 热插拔         │
│ Vue 3 + Nuxt UI     │                                                                       │ 映射引擎（纯 Rust，可测试）      │
 └────────────────────┘                                                                       │ SendInput 注入（Windows）       │
                                                                                              │ 配置 JSON 持久化                 │
                                                                                              │ HKCU Run 自启动                  │
                                                                                              └──────────────────────────────┘
```

- 输入映射页与捕获向导第二步：

![Wizard](docs/wizard.png)

- 输入检测页：

![输入检测](docs/input.png)

- **daemon 是唯一写入配置的进程**；GUI 的每次修改都发送 RPC，daemon 校验后原子写盘并返回最新快照。
- 配置窗口每次轮询 `snapshot` 刷新界面（默认约 110 ms，输入页 / 捕获约 55 ms）；关闭窗口后 daemon 不再有这类轮询。
- 捕获向导在 daemon 内完成手柄组合识别；配置窗口崩溃或关闭后，捕获租约最迟 8 秒过期，daemon 释放按键并恢复映射。
- 键位使用 W3C 物理键名（如 `ControlLeft`、`KeyK`、`NumpadEnter`），不再把 Windows VK 写进配置。

### 代码结构

```
Cargo.toml                  workspace
crates/
  core/                     平台无关：键位表、手柄模型、映射引擎、配置 schema、IPC 协议、v1 导入、自检
  ipc/                      本机 socket 传输（interprocess：命名管道 / Unix socket）
  daemon/                   常驻进程：SDL3、映射状态、平台注入 / 自启、IPC server、demo、selftest
  gui/                      Tauri 2 配置窗口
    web/                    Vue 3 + Vite + Nuxt UI + Tailwind 前端（src/ 源码，dist/ 构建产物）
    icons/                  应用图标
build.ps1                   构建前端与 daemon + GUI
tools/gen_icons.py          从脚本生成应用图标
legacy/egui-0.4/            重构前的单进程 egui 实现（归档，不参与构建）
docs/                       调研报告（GUI 方案与架构）
```

### GUI 前端

`crates/gui/web/` 是一个 Vue 3 + Vite 的 SPA，通过 Tauri 2 的 `@tauri-apps/api` 调用 Rust 壳暴露的
`daemon_call` / `key_catalog` / `ensure_daemon` 命令；页面本身不直接接触 SDL 或 IPC。

- **技术栈**：Vue 3 + Vite + TypeScript + vue-router（hash 路由）+ Nuxt UI 4 + Tailwind CSS 4。
- **主题**：沿用 cooltea 仓库的 Parchment 主题配置——`primary: clay`、`neutral: parchment`、Inter / JetBrains Mono、
  0.375rem 圆角与 `--ui-container: 90rem`；调色板和语义 token 在 `src/assets/css/theme.css`，调色板名配置在
  `vite.config.ts`。界面固定使用 Parchment 的暗色偏好。
- **入口与页面**：`src/main.ts` → `src/App.vue`（侧边栏、顶部状态栏、路由页、离线遮罩、捕获向导）；
  页面在 `src/views/`（`MappingsView`、`InputView`、`SettingsView`），通用组件在 `src/components/`。
- **状态与 IPC**：`src/composables/useDaemon.ts` 统一处理 snapshot 轮询、写命令和离线状态；
  `src/composables/useCaptureWizard.ts` 管理两步捕获向导与长按切换手势；`src/types/protocol.ts` 是
  `crates/core/src/protocol.rs` 的 TypeScript 镜像。
- **构建**：`pnpm --dir crates/gui/web build` 会先 Vite 构建到 `dist/`，再用 `vue-tsc` 类型检查；Tauri 的
  `frontendDist` 指向 `web/dist`。本地开发（热更新）在仓库根目录运行 `pnpm dev`，见上方「开发模式」。

### 新增 / 修改映射的主要 IPC

`Request` / `Response` 定义在 `crates/core/src/protocol.rs`，一行 JSON 一请求一响应：

- 读：`snapshot`
- 写：`set_enabled`、`set_binding`、`remove_binding`、`clear_bindings`、`set_toggle_combo`
- 捕获：`start_capture`、`cancel_capture`、`finish_binding`、`finish_toggle`
- 其它：`set_autostart`、`shutdown`

## 跨平台状态

架构和前端都是跨平台的；当前真正可用的注入后端只有 Windows：

- **Windows**：SDL3 读取 + SendInput 注入 + HKCU Run 自启，已实现。
- **macOS / Linux**：`crates/daemon/src/platform/unsupported.rs` 是占位实现，daemon 会通过界面显示「该平台尚未实现输入注入」；还需要做 CGEventPost（辅助功能权限、签名公证）/ X11 XTest、Wayland uinput（udev 权限），以及 LaunchAgent / XDG autostart。
- GUI 使用系统 WebView（Windows WebView2、macOS WKWebView、Linux WebKitGTK 4.1），因此各平台 UI 需要在对应平台重新验证。
- Wayland 下全局热键、前台窗口识别和覆盖层 HUD 本身受协议限制；这也是本次不把它们放进跨平台基线的原因。

详见 [`docs/gui-research.md`](docs/gui-research.md) 的 5.7 节。

## 验证

已在本机（Windows，Rust 1.92）验证：

- `cargo test -p cool-gamepad-core`：11 项单元测试通过（键位、配置 JSON、引擎、捕获、v1 导入、协议）
- `cool-gamepad-daemon --selftest`：引擎 13 项、捕获 2 项、v1 导入 1 项检查全部 PASS；SDL 识别到手柄
- daemon `--status` / `--quit` / 本机 IPC：通过 `--demo` 验证
- GUI 前端：`pnpm --dir crates/gui/web build`（Vite 构建 + `vue-tsc` 类型检查）通过；`cargo build --release -p cool-gamepad` 成功将前端资源嵌入 Tauri 产物。
- GUI 开发模式：`pnpm dev` 启动 Vite（约 0.7 秒就绪）、增量编译 debug 版 GUI 并打开真实 WebView2 窗口，窗口保持运行。
- GUI 交互（mock Tauri bridge，浏览器预览）：
  - 添加映射：两步捕获向导（手柄组合 / 摇杆 / 扳机 → 快捷目标或键盘组合 K + L）→ 保存并出现在列表
  - 快捷预设、删除、清空、暂停 / 恢复映射、总开关
  - 长按切换手势的捕获与清除、开机自启开关
  - 关闭 daemon 后进入离线遮罩，点击“启动 daemon”可重新拉起并恢复连接
  - 1060×640、900、1440、390、320 宽度下无横向溢出，输入检测页实时更新
- daemon 内存：`--demo` 约 **8.3 MB 工作集 / 1.7 MB 私有内存**；连接真实手柄待机时约 **14.7 MB 工作集 / 3.2 MB 私有内存**（本机测量；GUI 打开时另计）

未验证 / 尚未完成：

- 面向真实窗口 / 游戏的 SendInput 端到端测试本轮没有执行（注入实现沿用旧版并补充了键位映射；首次使用时建议先用记事本或输入检测页验证）
- 新版 Vue GUI 在真实 WebView2 窗口中的完整手动操作尚未逐项验证（此前交互用 mock bridge 验证；窗口创建失败 0x800700AA 的根因是 debug 版 exe 继承了 Low 完整性标签，现已由 `tools/dev.mjs` 处理）
- macOS / Linux 构建与注入
- 安装包（Tauri bundler）和 daemon sidecar 打包
- 系统托盘、开机自启以外的进程管理

## 已知限制

- 平台注入：目前仅 Windows。
- 不监视配置文件；外部编辑后需要重启 daemon。
- 捕获不到某些被窗口 / 系统保留的快捷键；请使用手动选键器。
- 仅第一个手柄；不支持宏、连发、按游戏切换配置。
- 配置窗口打开时的内存由 WebView2 决定，关窗即释放；常驻占用只看 daemon。
- 捕获向导期间映射暂停；若 GUI 崩溃，捕获租约 8 秒后自动恢复。
- 当前不提供系统托盘，配置窗口需要从快捷方式或可执行文件启动。

## 路线图

1. 托盘图标 + 从托盘打开配置窗口；Tauri 安装包 + daemon sidecar 打包
2. 配置文件热重载
3. macOS（CGEventPost、CGPreflightPostEventAccess、LaunchAgent）与 Linux X11 后端
4. Linux Wayland uinput 后端和权限引导
5. 可选：只作为 Windows 特性的轻量 HUD / 前台的 per-game 配置

## License

MIT（见 [LICENSE](LICENSE)）。
