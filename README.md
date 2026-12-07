# 星曜夺宝 · 原生兼容版

本分支仅保留 Win32 / Rust 原生兼容版。现代版在 [main](https://github.com/kkkcreate/lucky-spin/tree/main) 分支独立维护。

目标为 Windows 7 SP1 及以上的 32 / 64 位系统。32 位 EXE 静态链接运行库，无需安装、无需 WebView2。已在 Windows 11 x64 验证，尚未在 Win7 实机验证。

支持单抽、五连抽、立体水晶自转、奖品图片上传和展示、奖池导入导出、记录删除与清空、CSV 导出、空奖池提示。无跳过动画选项。

奖品管理中可填写指定中奖次数，例如 2,5,10。指定规则优先于随机权重并预留库存。五连抽逐次处理，库存不足时整批失败、不扣库存、不增加次数。

每次启动恢复重置库存并将本轮次数归零；“重置”按钮执行相同操作，保留记录与规则。保存设置后再重置，未保存编辑会丢弃。旧数据以当前库存初始化重置库存。

数据与图片保存在 EXE 旁的 data/lottery.json；换电脑时携带 EXE 和 data 文件夹。

## 构建

需要 Visual Studio C++ 构建工具、Windows SDK、Rust 1.77.2 和 i686-pc-windows-msvc 目标。

~~~powershell
./scripts/build-compatible.ps1
cd native-compat
cargo +1.77.2 test --release --locked
~~~

输出 dist/LuckySpin-Compatible-3.0.0-x86.exe。native-compat 内包含独立的 model、storage 和 defaults，不依赖现代版源码。
