# Winc Scroll to Bottom

代码插件，在右下角状态栏显示向下箭头。点击箭头可为当前标签单独开启或关闭自动滚动；开启后，编辑内容变化时会滚动到末尾。切换标签会显示该标签自己的开关状态。

插件只监视活动文档的版本号，不读取或保存文档内容。为了跟踪工作区外的标签，清单申请了全部文件访问权限；安装时请按需批准。

## 本地构建

需要 Rust 2024 edition 工具链。

```sh
cargo test -p winc-scroll-down
cargo build --release -p winc-scroll-down
mkdir -p plugins/scroll-down/.winc-bin
cp target/release/winc-scroll-down plugins/scroll-down/.winc-bin/
```

然后在 Winc 中从 **Settings > Plugins** 安装 `plugins/scroll-down` 文件夹。Windows 构建产物名为 `winc-scroll-down.exe`。

## English

A Winc code plugin that adds a down-arrow status item at the bottom right. Click it to toggle auto-scroll for the current tab. The state is kept per document, and enabled tabs follow document changes to the end. The plugin watches active-document revision numbers without reading or storing document contents. Its manifest requests access to all files so it can follow tabs outside the workspace; approve that permission only if appropriate.

Build and test with `cargo test -p winc-scroll-down` and `cargo build --release -p winc-scroll-down`. Copy the executable into `plugins/scroll-down/.winc-bin/` before installing that folder in Winc.
