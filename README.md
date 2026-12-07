# 星曜夺宝

Rust 开发的 Windows 抽奖应用，提供原生兼容版和 Tauri 现代版。两个版本均免安装运行，数据保存在 EXE 旁边，适合 U 盘携带。

| 版本 | 程序 | 目标系统 | 运行依赖 |
| --- | --- | --- | --- |
| 原生兼容版 | `LuckySpin-Compatible-3.0.0-x86.exe` | Windows 7 SP1 及以上，32 位和 64 位 | Windows 系统组件，无需 WebView2 或额外 VC++ 运行库 |
| 现代版 | `LuckySpin-Rust-2.0.1-Windows.exe` | Windows 10/11，64 位 | Microsoft Edge WebView2 |

原生版使用 Win32 控件和 GDI 绘制蓝金舞台、水晶、旋转动画和奖励卡片，优先保证兼容性；界面与现代版不同，不是游戏 3D 动画的完整复刻。单个 x86 EXE 通过 Windows 的 32 位兼容层在 x64 系统运行，无需另装 64 位版本。不支持 Windows XP、Vista 或 Windows RT。

**兼容性验证边界：**已在开发电脑的 64 位 Windows 上运行 x86 版本并测试；构建固定 Rust 1.77.2、静态 CRT、PE 子系统 6.01，并检查导入依赖。当前没有 Windows 7 或原生 32 位系统测试环境，这两项属于目标兼容范围，尚未完成实机验证。

## 功能

- 蓝金风格的水晶舞台、旋转光效、音效，支持单抽和五连抽。
- 结算页显示奖品卡片，底部只有“确定”按钮。
- 奖品管理支持名称、图片、品质、描述、中奖权重与库存。
- 原生版选择本地 PNG、JPG 或 WebP 后即时预览；保存时嵌入奖池数据，主界面奖品卡和结算卡显示同一张图片。超过 6 款奖品可翻页查看。
- 原生版采用星光渐变背景、多面水晶、旋转星环、品质色边框和金色按钮；未上传图片时显示对应奖品图标。
- 水晶保持直立，绕竖直中心轴持续自转，通过三维透视、切面遮挡和动态明暗展示不同侧面；无上下浮动，抽奖时平滑加速。原生版不提供跳过动画选项。
- 支持奖池 JSON 导入、导出，也兼容旧版 lottery.json 中的奖池设置。
- 支持单条删除和清空抽奖记录，导出 CSV；删除记录不返还库存或重置累计次数。
- 空奖池、库存耗尽或全部暂停发放时提醒用户配置奖品。

## 运行

优先免安装和兼容旧系统时，双击 `dist/LuckySpin-Compatible-3.0.0-x86.exe`。目标电脑不需要 Rust、Node.js、WebView2 或开发工具。现代版则需要系统安装 Microsoft Edge WebView2 运行时。

```text
抽奖应用/
├─ LuckySpin-Compatible-3.0.0-x86.exe
└─ data/
   └─ lottery.json
```

`lottery.json` 保存活动名称、奖品图片、权重、库存、记录和累计次数。换电脑时携带 EXE 和整个 data 文件夹，仅复制 EXE 不包含已有数据。退出后再备份文件或安全弹出 U 盘。现代版额外生成 `data/.webview` 缓存，原生版不生成此缓存。两个版本不能同时打开同一份数据。指定中奖和每轮重置仅由原生兼容版执行；使用这些设置时请使用兼容版，避免用现代版编辑同一份奖池。

首次运行没有便携数据时，会从本机旧版 `%APPDATA%/astral-lucky-spin/lottery.json` 复制完整数据并提示，旧文件保留。已有便携数据优先。同一份数据使用文件锁，阻止多个实例同时写入。读写失败会报错，不会切换到其他保存位置或自动重置数据。

## 奖池设置

中奖概率为当前奖品权重除以可抽奖品权重总和。随机抽奖中权重为 0 或可用库存为 0 时不参与；原生兼容版的指定规则优先并预留对应库存，详见下文。库存 -1 表示不限量。五连抽逐次抽取，允许重复中奖；库存不足以完成五次时整批失败，不扣库存。

“奖品管理 → 导出奖池”保存当前编辑的活动名称和奖品，包含图片及当前库存，不含历史记录或累计次数。“导入奖池”校验后显示在管理界面，点击“保存设置”才替换奖池，关闭管理界面则放弃导入。最多 30 个奖品，JSON 文件上限 100 MB，单张图片支持小于 2 MB 的 PNG、JPG、WebP。

原生版上传图片时会按比例缩小到最长边 512 像素并保存为 PNG，保留透明通道。图片不会上传到服务器，也不依赖原图片路径。奖池导入导出包含图片；复制 EXE 和 data 文件夹到 U 盘或其他电脑后，图片仍可展示。

抽奖结果在动画播放前保存。最近 10,000 条记录会被保留，界面展示最近 200 条，CSV 可导出全部保留记录。内置奖品是演示配置，请在正式活动前修改。

## 构建

开发环境需要 Windows、Rust MSVC 工具链、Visual Studio C++ Build Tools 和 Windows SDK。

原生兼容版：

```powershell
rustup toolchain install 1.77.2 --profile minimal
rustup target add i686-pc-windows-msvc --toolchain 1.77.2
.\scripts\build-compatible.ps1
```

使用锁定的依赖版本。不要直接升级兼容版工具链；Rust 1.78 开始常规 Windows 目标的最低系统版本提高到 Windows 10，见 [Rust 官方说明](https://blog.rust-lang.org/2024/02/26/Windows-7/)。`native-compat/app.manifest` 嵌入 Common Controls v6 声明，程序以普通用户权限运行。

现代版：

```powershell
.\scripts\build.ps1
```

或直接使用 Cargo，生成文件位于 `src-tauri/target/release/lucky-spin-rust.exe`：

```powershell
cargo build --release --locked --manifest-path src-tauri/Cargo.toml
```

构建不需要 Node.js。Tauri 直接将 `src` 中的 HTML、CSS、JavaScript 嵌入 EXE，所有抽奖和文件持久化逻辑在 Rust 中实现。

## 测试

Rust 测试覆盖库存、权重校验、空奖池、导入兼容、旧数据迁移、文件锁、目录移动与损坏数据保护：

```powershell
cd native-compat
cargo test --release --locked
```

现代版共享同一套核心逻辑，使用其当前工具链测试：

```powershell
cargo test --release --locked --manifest-path src-tauri/Cargo.toml
```

可选的真实窗口测试需要 Node.js 和已安装的 Edge。测试在独立临时目录中运行，不修改真实活动数据：

```powershell
npm ci
npm run test:e2e
```

`package.json` 只用于安装 Playwright 测试工具，不参与应用构建和运行。

## 代码结构

- `src-tauri/src/model.rs`：奖池校验、随机抽奖与数据结构。
- `src-tauri/src/storage.rs`：便携数据、文件锁与原子保存。
- `src-tauri/src/main.rs`：窗口、命令接口和文件导出。
- `src-tauri/defaults.json`：内置演示奖池。
- `native-compat/src/ui.rs`：原生窗口、奖池管理、导入导出和抽奖交互。
- `native-compat/src/paint.rs`：GDI 舞台、图片和结算卡片绘制。
- `native-compat/src/main.rs`：原生入口，复用现有 Rust 数据和抽奖模块。
- `scripts/build-compatible.ps1`：Win7 目标、x86、静态运行库构建。
- `src/`：Tauri 界面及 Rust 调用桥接。
- `scripts/build.ps1`：Windows 构建和产物复制。
- `tests/rust-smoke.cjs`：真实窗口和便携迁移验证。

仓库不包含 Electron 或独立浏览器版。用户数据、运行缓存、构建产物和测试截图均排除在 Git 之外。发布文件未配置代码签名证书。

### 原生兼容版：指定中奖与重置

在奖品管理中，为奖品填写“指定中奖次数”，例如 `2,5,10`，表示每轮第 2、5、10 次获得该奖品。所有奖品之间的次数不能重复，次数范围为 1–1000000；留空按权重随机抽取。指定规则优先于随机权重，即使权重为 0 也会在指定次数发放。未来指定奖品的库存会预留，不会被普通随机抽奖提前消耗。

五连抽按照连续五个次数逐个计算；任何一步库存不足，整批失败，不扣库存、不增加本轮次数，也不新增记录。

“库存”是当前剩余量，“重置库存”是新一轮的初始量（-1 为不限量）。每次启动自动恢复重置库存、本轮计数归零；管理界面的“重置”按钮执行相同操作，保留历史记录和规则。修改后请先保存设置，重置使用已保存的设置并丢弃未保存编辑。导入导出包含 `resetStock` 与 `scheduledDraws` 字段。旧奖池首次升级时将当前库存作为重置库存，可在管理界面调整。

本轮计数仅保存在内存中，主界面显示本次抽奖次数；历史累计数仍用于保留记录，不参与指定规则。以上设置适用于原生兼容版。
