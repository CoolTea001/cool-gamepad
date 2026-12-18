# cool-gamepad

> **`feat/rune-ui` 分支新增了 Rune 原生 UI 重构，见 [apps/rune/README.md](apps/rune/README.md)。**
> 它用 [Rune](https://github.com/anomalyco/rune) 的 GPU 自绘 UI 代替本文件的 Tauri 配置窗口；
> 旧 Tauri 实现仍在 `apps/desktop/` 作为对照。试跑：
> `cargo run -p cool-gamepad-rune`，截图在 [docs/rune/](docs/rune/)。
> 该实现目前是实验性 PoC，尚未替换主线，平台验证范围见前述 README。

把 Windows / macOS / Linux 手柄按键映射成键盘和鼠标。当前版本 **v0.6.0**，是**单个 Tauri 应用**：

| 组成 | 角色 |
|---|---|
| 系统托盘 | **常驻**：后台读取手柄、执行映射、注入键鼠、保存配置。没有窗口时也在运行。 |
| 配置窗口 | **按需打开**：Tauri 2 + Vue 3 + Vite + Nuxt UI + Tailwind CSS。关闭窗口即销毁 WebView，托盘继续工作。 |

关闭配置窗口不是"藏起来"，而是真的销毁窗口：WebKit / WebView2 的整棵进程树会随之退出，所以托盘常驻时没有 WebView 开销。这一点在下面的「资源占用」里有实测数据。

> ## 为什么不再拆成 daemon + GUI
>
> v0.5 拆成"常驻 daemon + 按需 GUI"，靠本机 IPC 通信。问题是它并没有因此更容易跨平台：跨平台的障碍在**输入注入后端**（SendInput / CGEventPost / XTest），而不在进程拆分。拆分反而多了一个 IPC 协议、一个进程和一套快照轮询。
>
> v0.6 把它们合成一个 Tauri 进程，用 `gilrs`（三平台手柄后端 + SDL 映射库）和 `enigo`（三平台注入）替代手写的 SDL3 + Win32 FFI。代码少了一半，三个平台的注入路径都真实存在，代价只是托盘常驻时多一个空的 Tauri 主进程（几 MB）。

## 功能

- 手柄按键 / 组合键 → 键盘键 / 组合键（最多 8 个键，按住保持，松开逆序释放）
- 右摇杆 → 鼠标移动；LT / RT → 滚轮向下 / 向上
- 鼠标左 / 右 / 中键输出
- 手柄组合按住 2 秒切换映射开关（暂停时也生效）
- 捕获向导：按下手柄组合 → 选择输出；支持手动选键
- 快捷预设、删除、清空、暂停 / 恢复映射
- 托盘菜单：打开窗口、切换映射、退出
- 单实例：再次启动只会把窗口叫出来
- 登录时自动启动（`--hidden`，登录后只进托盘，不闪窗口）
- **模拟手柄**：没有实体手柄也能测映射，按 Xbox 布局标注 A / B / X / Y 面键

## 模拟手柄（没有硬件时测试）

「模拟手柄」页插一只虚拟手柄，用鼠标点或键盘按，Cool Gamepad 会像收到真实手柄一样处理：映射照常触发，捕获向导能录到组合键，事件日志也会出现按键。

关键点是它**不是回放或假界面**：虚拟手柄喂的是控制器线程产出的同一份 `Pad` 快照，走同一个引擎、同一套捕获逻辑。唯一区别是输出只记录、不注入——测试映射不会真的按到当前窗口。

| 操作 | 方式 |
|---|---|
| 连接 / 断开 | 右上角按钮，或按 `C` |
| 面键 | 点手柄，或 `J` `K` `L` `;` |
| 肩键 | 点 LB / RB，或 `Q` `E` |
| 十字键 | 点方向，或直接用方向键 |
| 开始 / 返回 | 点中间两颗胶囊，或 `Enter` / `Backspace` |
| 扳机 LT / RT | 按住不放，模拟模拟量逐渐拉满；或 `W` / `S` |
| 摇杆 | 在摇杆上按住拖动 |

右侧「引擎输出」列出引擎本该注入的键鼠事件与时间戳，「命中的映射」高亮当前被满足的输入。虚拟手柄连接期间会接管真实手柄，关闭窗口即自动断开。

> 快捷键在切换页面后仍然生效（它是设备，不是页面视图），但不会在输入框里触发。`Enter` / `Space` 在焦点位于按钮等可激活控件时让给控件本身。

## 界面

![输入映射页](docs/mapping.png)

模拟手柄页（虚拟手柄驱动真实引擎，输出只记录不注入）：

![模拟手柄页](docs/simulator.png)

## 安装与运行

需要 **Rust 1.92+**、**Node.js 22+**、**pnpm 11+**。

```bash
pnpm install
pnpm build          # 构建前端 + release 二进制
```

产物：`target/release/cool-gamepad`（Windows 下是 `cool-gamepad.exe`）。

开发模式（Vite 热更新 + Rust 增量编译）：

```bash
pnpm dev
```

### 命令行

| 参数 | 作用 |
|---|---|
| `--hidden` | 启动时不打开窗口，只进托盘（自启使用） |
| `--selftest` | 打印诊断报告：平台、可注入按键数、配置文件、手柄列表、核心自检 |
| `--version` | 打印版本 |
| `--help` | 用法 |

```bash
./target/release/cool-gamepad --selftest
```

## 平台差异

三个平台共用同一套引擎和三张键码表（由 `tools/gen_keys.py` 生成），但系统权限不同：

| | Windows | macOS | Linux |
|---|---|---|---|
| 手柄读取 | XInput（gilrs，Xbox 兼容手柄） | IOKit HID（gilrs） | evdev（gilrs） |
| 键鼠注入 | `SendInput` | `CGEventPost` | XTest（X11 / XWayland） |
| 需要授权 | 无（目标程序提权时需同权限运行） | **辅助功能**：系统设置 → 隐私与安全性 → 辅助功能 | X11 通常无需授权；Wayland 原生注入需 portal |
| 自启方式 | HKCU `Run` | LaunchAgent | `~/.config/autostart/*.desktop` |
| 托盘 | 原生 | 菜单栏（模板图标） | libappindicator / KSNI |

几点需要提前知道：

- **Windows 用 XInput，不用 WGI**：`Windows.Gaming.Input` 只在本进程拥有前台窗口时才上报输入，而映射器恰恰要常驻托盘、在游戏位于前台时后台读取，关掉配置窗口后更是没有任何窗口；所以 Windows 构建关闭了 gilrs 默认的 WGI 后端，改用 XInput。代价是只识别 Xbox 兼容手柄（Xbox 360 / One / Series，USB、无线接收器或蓝牙均可）。当前只做 Xbox 类型手柄适配，不专门支持 PlayStation / Switch 手柄；需要时可用 Steam Input、DS4Windows 等工具把它们伪装成 Xbox 手柄。
- **macOS 缺辅助功能权限时注入会被系统丢弃**，界面顶部会显示红色横幅并给出授权路径。首次启动会弹出系统授权提示；用 `--hidden` 自启时不会弹，需要手动去设置里勾选。
- **Linux 的托盘依赖桌面环境**：GNOME 需要 AppIndicator 扩展，KDE 原生支持。libappindicator 后端不上报左键单击事件，所以托盘菜单里始终有一个「打开窗口」项，不要依赖"单击图标唤出窗口"。
- **Wayland**：默认走 XWayland + XTest。原生 Wayland 注入（`wayland` / `libei` 特性）还没启用，在纯 Wayland 会话下映射可能无效。
- **按键差异**：macOS 没有 PrintScreen / ScrollLock / Pause，Linux 的 ISO 102nd 键（`IntlBackslash`）没有稳定 keysym。这些键在该平台上不会出现在选键列表里，已有配置导入时会被拒绝并提示。

## 配置

配置由应用自己持有，保存在：

| 平台 | 路径 |
|---|---|
| Windows | `%APPDATA%\cool-gamepad\mappings.json` |
| macOS | `~/Library/Application Support/cool-gamepad/mappings.json` |
| Linux | `$XDG_CONFIG_HOME/cool-gamepad/mappings.json` |

不可写时回退到可执行文件同目录（便携用法）。也可以用 `COOL_GAMEPAD_CONFIG_DIR` 覆盖。

```json
{
  "version": 2,
  "enabled": true,
  "toggle_combo": 48,
  "bindings": [
    { "source": { "type": "right_stick" }, "target": { "type": "mouse_move" } },
    { "source": { "type": "lt" }, "target": { "type": "wheel_down" } },
    { "source": { "type": "buttons", "mask": 4096 }, "target": { "type": "keys", "keys": ["ControlLeft", "KeyK"] } }
  ]
}
```

- `mask` 是手柄按键位掩码（`A` = `0x1000`，`B` = `0x2000`，`X` = `0x4000`，`Y` = `0x8000`，`LB` = `0x0100`…）。
- 键名是 W3C `KeyboardEvent.code`（`KeyA`、`Digit1`、`ControlLeft`、`F1`…）。
- 应用不监视手改文件；编辑后需要重启（或在窗口里修改，会即时生效并落盘）。
- 旧版 v1 的 `mappings.txt` 会在首次启动时自动导入并另存为 v2，旧文件保留。

## 安全行为

- **安全释放**：进入捕获、修改 / 删除映射、暂停映射、手柄断开、应用退出时都会释放已按下的键。
- **窗口关闭即取消捕获**：捕获向导打开时引擎处于释放状态，如果此时关掉窗口，捕获会一并取消，不会留下"永远暂停"的映射。
- **单实例**：第二次启动会把已有窗口叫到前台，不会出现两个进程抢同一个手柄。

## 资源占用（本机实测）

macOS 26 / Apple Silicon，release 构建，`footprint` 读取物理内存：

| 状态 | 物理内存 | CPU | WebView 进程 |
|---|---|---|---|
| 窗口打开 | 33 MB | 0.0% | WebContent + GPU + Networking |
| **窗口关闭，仅托盘** | **33 MB** | **0.0%** | **无（已退出）** |
| `--hidden` 冷启动，从未开窗 | 35 MB | 0.0% | 无 |

关键点不是数字本身，而是**关窗后 WebView 进程真的消失了**：`ps` 里该应用的 `WebKit.WebContent` / `WebKit.GPU` / `WebKit.Networking` 全部退出，只剩主进程。这正是 `WindowEvent::CloseRequested` 里调用 `destroy()` 而不是 `hide()` 的原因。

输入线程在空闲时阻塞在 `gilrs::next_event_blocking`，只有手柄有动作时才按 250 Hz 重读，所以空闲 CPU 是 0.0% 而不是"很低"。

## 架构

```
apps/desktop/
  src-tauri/            Tauri 应用（Rust 侧即是全部后台逻辑）
    src/
      lib.rs            应用装配、命令、窗口生命周期、托盘事件
      state.rs          AppState + SharedState（唯一锁入口）、快照
      controller.rs     手柄线程：gilrs → Pad → engine → injector
      injector.rs       三平台注入封装（enigo），权限状态
      tray.rs           托盘图标与菜单（仅在状态变化时重建）
      config_store.rs   配置读写、v1 迁移、原子写入
      autostart.rs      登录自启（tauri-plugin-autostart）
  web/                  Vue 3 配置窗口（Nuxt UI + Tailwind）
crates/core/            平台无关核心：映射模型、引擎、捕获、键表、v1 导入
tools/
  gen_keys.py           生成 crates/core/src/keys.rs（三平台键码表）
  dev.mjs               开发模式
  build.mjs             发布构建
```

数据流：`controller.rs` 读手柄 → `AppState::on_pad` 跑引擎 → `Injector` 注入。窗口通过 `snapshot` 命令只读地拿整份状态，通过 `set_binding` 等命令写入；窗口不参与映射，关掉它映射照常。

模拟手柄走的是同一条链路：`sim_*` 命令把虚拟状态写进 `AppState`，控制器线程下一轮把 `Pad` 喂给同一个引擎，只是 `on_sim_pad` 把输出记进 `SimView.outputs` 而不交给 `Injector`。所以「模拟」在两个地方各只差一行：输入来源和输出的出口。

## 开发

```bash
pnpm dev              # 开发模式
pnpm build            # release 构建（含前端）
pnpm typecheck        # 前端类型检查
cargo test            # Rust 测试（46 项）
cargo clippy --all-targets
pnpm gen:keys         # 改完 tools/gen_keys.py 后重新生成键表
```

### 加一个按键

只改 `tools/gen_keys.py` 里的一行（Windows VK / macOS CGKeyCode / X11 keysym），然后 `pnpm gen:keys`。`crates/core/src/keys.rs` 是生成文件，不要手改。

### 加一个平台

`injector.rs` 里的 `platform_key()` 是唯一需要按平台分叉的地方；其余逻辑（引擎、捕获、配置、UI）都已经是平台无关的。

## 测试与验证

- `cargo test`：46 项通过（核心 19 项 + 应用状态 9 项 + 端到端状态流 18 项，含捕获流程、无窗口时映射继续运行、手势切换、非法绑定拒绝，以及模拟手柄驱动引擎 / 释放按键 / 喂捕获向导 / 触发长按切换 / 摇杆与扳机连续输出）。
- `cool-gamepad --selftest`：引擎 13 项、捕获 2 项、v1 导入 1 项全部 PASS。
- 手动验证（macOS release）：窗口渲染真实配置、关窗后 WebView 进程退出且 CPU 0%、第二次启动唤回窗口、`--hidden` 只进托盘、`--version` / `--selftest` 正常。
- 手动验证（Windows debug / release，Xbox Wireless Controller 通过蓝牙连接）：`--selftest` 列出 `Xbox Controller`；《原神》位于前台、Cool Gamepad 窗口不在前台时，输入线程仍收到左摇杆、右扳机与 A / X 按键，输入映射页显示的轮询频率随之在 32–136 Hz 间变化；`pnpm typecheck` 通过。

未验证：

- **Linux 未在本机构建运行**。Linux 的依赖（gilrs evdev、enigo XTest）已编译进对应目标的代码路径，但没有实机手柄与注入测试。Windows 已能构建运行并验证了 XInput 的后台读取（见上），但本轮尚未验证 SendInput 的端到端按键注入。
- 面向真实游戏的注入端到端测试未执行；首次使用建议先用记事本或「输入检测」页验证。
- 模拟手柄的注入路径（真实按下键盘）未做端到端验证；它按设计只记录不注入。
- 安装包（Tauri bundler）未打包验证。
- 原生 Wayland 注入未实现。

## 已知限制

- 带反作弊 / 内核级输入过滤的游戏，或者以管理员身份运行的游戏，可能拒绝或看不到注入；后者在 Windows 上需要同权限运行。
- 手柄热插拔后如果新设备没有被 gilrs 识别（映射库里没有它），会退回第一个可用手柄。

## 许可

MIT，见 [LICENSE](LICENSE)。
