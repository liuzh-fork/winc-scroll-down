# Winc Scroll to Bottom

Winc 代码插件，提供两个功能：

1. **自动滚动到底部**：在右下角状态栏显示向下箭头（`⇩` / `↓`）。点击箭头可为当前标签单独开启或关闭自动滚动；开启后，编辑内容变化时会滚动到末尾。切换标签会显示该标签自己的开关状态。
2. **自动换行切换（`Alt+Z`）**：在 VS Code 快捷键模式下按 `Alt+Z`，或点击右下角状态栏的换行图标（`→` / `↵`），即可切换自动换行显示。插件会修改用户配置文件 `config.json` 中的 `editor.wordWrap` 并保留其余配置与注释；如果窗口未立即刷新，切换一次窗口焦点（Alt+Tab）即可生效。若你在 `keyboard.shortcuts` 中为其他目标绑定了 `alt+z`，Winc 会让你的自定义绑定优先，不会冲突。

插件只监视活动文档的版本号，不读取或保存文档内容。为了跟踪工作区外的标签与写入用户 `config.json`，清单申请了全部文件访问权限；安装时请按需批准。

## 从 GitHub 安装（推荐）

GitHub Actions 会在每次代码更新推送到 `main` 后自动构建六个平台的可执行程序（macOS / Linux / Windows 的 x64 与 arm64），打包发布到 GitHub Release，并把带校验的 `main.binaries` 写回 `plugins/scroll-down/plugin.json`。

在 Winc 中打开 **Settings > Plugins > Install from Git…**（从 Git 安装），输入仓库地址：

```text
https://github.com/liuzh-fork/winc-scroll-down
```

Winc 克隆仓库后按 `main.binaries` 下载对应平台的预编译程序 ZIP，核对大小与 SHA-256，并解压到插件目录的 `.winc-bin` 中，随后即可启用插件（无需本机安装 Rust）。后续在插件页面点击更新即可拉取新版本。

## 本地构建与开发安装

需要 Rust 2024 edition 工具链。

```sh
cargo test -p winc-scroll-down
cargo build --release -p winc-scroll-down
mkdir -p plugins/scroll-down/.winc-bin
cp target/release/winc-scroll-down plugins/scroll-down/.winc-bin/
```

然后在 Winc 中从 **Settings > Plugins** 安装 `plugins/scroll-down` 文件夹。Windows 构建产物名为 `winc-scroll-down.exe`。清单检查可运行 `winc plugin check plugins/scroll-down`。

## English

A Winc code plugin with two features:

1. **Scroll to bottom**: adds a down-arrow status item at the bottom right (`⇩` / `↓`). Click it to toggle auto-scroll for the current tab; enabled tabs scroll to the end on document changes.
2. **Word wrap toggle (`Alt+Z`)**: in VS Code keymap mode, press `Alt+Z` or click the word-wrap status icon (`→` / `↵`) to toggle `editor.wordWrap` in your user `config.json`. Other settings and comments are preserved. If the wrap layout does not refresh immediately, switching window focus away and back (Alt+Tab) applies it.

### Install from GitHub

GitHub Actions builds prebuilt binaries for macOS, Linux, and Windows (x64 and arm64) on every source push to `main`, publishes them to GitHub Releases, and records their URLs, sizes, and SHA-256 digests in `main.binaries` in `plugins/scroll-down/plugin.json`.

In Winc, open **Settings > Plugins > Install from Git…** and enter:

```text
https://github.com/liuzh-fork/winc-scroll-down
```

Winc downloads the matching archive for your machine, verifies it, and unpacks it into `.winc-bin`. To build locally instead, run `cargo test -p winc-scroll-down` and `cargo build --release -p winc-scroll-down`, and copy the executable into `plugins/scroll-down/.winc-bin/` before installing that folder in Winc.
