# 星曜夺宝 · Windows 现代版

本分支仅保留 Rust / Tauri 现代版，适用于 Windows 10 / 11，使用 Microsoft Edge WebView2 运行时。当前打包目标为 Windows x64。EXE 无需安装；目标电脑缺少 WebView2 时需先安装微软运行时。

Windows 7 原生兼容版独立维护于 [codex/win7-compatible](https://github.com/kkkcreate/lucky-spin/tree/codex/win7-compatible)，不与本分支混放源码。

## 功能

- 单抽、五连抽、奖品图片和结算卡片，结算只保留确定按钮。
- 保留现代版原有水晶效果；移除跳过动画选项。
- 奖品名称、描述、品质、随机权重、库存、指定中奖次数和重置库存管理。
- PNG / JPG / WebP 图片上传、即时预览和移除；图片不超过 2 MB，等比例压缩到 512 像素以内并嵌入奖池。
- 奖池 JSON 导入导出，记录单条删除、清空和 CSV 导出，空奖池提示。

## 指定中奖与重置

给奖品填写指定中奖次数（例如 2,5,10），对应本轮第 2、5、10 抽发放。不同奖品不能占用同一次数。指定规则优先于权重，权重为 0 也会在指定次数发放；随机抽取会预留未来指定奖品的库存。

五连抽按连续五次处理；如果任一步库存不足，整批取消，不扣库存、不增加本轮次数、不新增部分记录。

库存表示当前剩余量，重置库存表示每轮初始量，-1 表示不限量。每次启动自动恢复重置库存并从第 1 抽开始；管理界面“重置”按钮执行相同操作，保留历史记录和规则。重置使用已保存设置，丢弃未保存编辑。旧奖池首次升级时以当前库存初始化重置库存，可手动调整。

## 便携数据

数据位于 EXE 旁的 data/lottery.json；图片随奖池保存，不依赖原图片路径。WebView2 缓存位于 data/.webview。换电脑时复制 EXE 和整个 data 文件夹。两个分支使用兼容的奖池字段，但不能同时打开同一份数据。历史累计数保留，启动时忽略上轮计数。

## 构建与验证

安装 Rust、Visual Studio C++ 构建工具和 Windows SDK，然后运行：

~~~powershell
./scripts/build.ps1
cargo test --release --locked --manifest-path src-tauri/Cargo.toml
~~~

输出：dist/LuckySpin-Rust-2.1.0-Windows.exe。

可选真实 WebView2 端到端测试（使用隔离测试数据，不修改正式奖池）：

~~~powershell
npm ci
npm run test:e2e
~~~

Node.js 仅用于测试，应用运行不需要 Node.js。
