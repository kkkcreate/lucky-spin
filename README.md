# 星曜夺宝

Rust + Tauri 开发的 Windows 抽奖应用，使用系统 WebView2 显示界面。免安装运行，数据保存在 EXE 旁边，适合 U 盘携带。

## 功能

- 蓝金风格的水晶舞台、旋转光效、音效，支持单抽和五连抽。
- 结算页显示奖品卡片，底部只有“确定”按钮。
- 奖品管理支持名称、图片、品质、描述、中奖权重与库存。
- 支持奖池 JSON 导入、导出，也兼容旧版 lottery.json 中的奖池设置。
- 支持单条删除和清空抽奖记录，导出 CSV；删除记录不返还库存或重置累计次数。
- 空奖池、库存耗尽或全部暂停发放时提醒用户配置奖品。

## 运行

双击构建生成的 `dist/LuckySpin-Rust-2.0.1-Windows.exe`。目标电脑需要 Microsoft Edge WebView2 运行时，不需要 Rust、Node.js 或开发工具。

```text
抽奖应用/
├─ LuckySpin-Rust-2.0.1-Windows.exe
└─ data/
   ├─ lottery.json
   └─ .webview/
```

`lottery.json` 保存活动名称、奖品图片、权重、库存、记录和累计次数；`.webview` 是运行缓存。换电脑时携带 EXE 和整个 data 文件夹。退出后再备份文件或安全弹出 U 盘。

首次运行没有便携数据时，会从本机旧版 `%APPDATA%/astral-lucky-spin/lottery.json` 复制完整数据并提示，旧文件保留。已有便携数据优先。同一份数据使用文件锁，阻止多个实例同时写入。读写失败会报错，不会切换到其他保存位置或自动重置数据。

## 奖池设置

中奖概率为当前奖品权重除以可抽奖品权重总和。权重为 0 或库存为 0 时不参与抽奖；库存 -1 表示不限量。五连抽逐次抽取，允许重复中奖；库存不足以完成五次时整批失败，不扣库存。

“奖品管理 → 导出奖池”保存当前编辑的活动名称和奖品，包含图片及当前库存，不含历史记录或累计次数。“导入奖池”校验后显示在管理界面，点击“保存设置”才替换奖池，关闭管理界面则放弃导入。最多 30 个奖品，JSON 文件上限 100 MB，单张图片支持小于 2 MB 的 PNG、JPG、WebP。

抽奖结果在动画播放前保存。最近 10,000 条记录会被保留，界面展示最近 200 条，CSV 可导出全部保留记录。内置奖品是演示配置，请在正式活动前修改。

## 构建

开发环境需要 Windows、Rust MSVC 工具链、Visual Studio C++ Build Tools 和 Windows SDK。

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
- `src/`：Tauri 界面及 Rust 调用桥接。
- `scripts/build.ps1`：Windows 构建和产物复制。
- `tests/rust-smoke.cjs`：真实窗口和便携迁移验证。

仓库不包含 Electron 或独立浏览器版。用户数据、运行缓存、构建产物和测试截图均排除在 Git 之外。发布文件未配置代码签名证书。
