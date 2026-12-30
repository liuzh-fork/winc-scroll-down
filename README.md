# Winc Scroll to Bottom

Winc 代码插件，提供两个功能：

1. **自动滚动到底部**：在右下角状态栏显示向下箭头（`⇩` / `↓`）。点击箭头可为当前标签单独开启或关闭自动滚动；开启后，编辑内容变化时会滚动到末尾。切换标签会显示该标签自己的开关状态。
2. **自动换行切换（状态栏图标）**：点击右下角状态栏的换行图标（`→` / `↵`）即可切换自动换行显示。插件不会抢占或绑定 `Alt+Z` 快捷键；在 VS Code 快捷键模式下，`Alt+Z` 仍由 Winc 原生处理。图标切换通过修改用户配置文件 `config.json` 中的 `editor.wordWrap` 实现，保留其余配置与注释；如果窗口未立即刷新，切换一次窗口焦点（Alt+Tab）即可生效。

插件只监视活动文档的版本号，不读取或保存文档内容。为了跟踪工作区外的标签与写入用户 `config.json`，清单申请了全部文件访问权限；安装时请按需批准。

## 从 GitHub 安装（推荐）

开发阶段 GitHub Actions 只构建 **Windows x64** 版本（`windows-x64`）。每次代码更新推送到 `main` 后，Action 会构建 `winc-scroll-down.exe`、发布 GitHub Release，并把该 Release 压缩包的下载地址、SHA-256 和大小写入 `plugins/scroll-down/plugin.json` 的 `main.binaries`，自动提交回 `main`。

### 方式一：从 Git 地址安装（最省事）

在 Winc 中打开 **Settings > Plugins > Install from Git…**（从 Git 安装），输入仓库地址：

```text
https://github.com/liuzh-fork/winc-scroll-down
```

Winc 克隆仓库后按 `main.binaries` 自动下载 `scroll-down-windows-x64.zip`（里面只有 `winc-scroll-down.exe`），核对大小与 SHA-256，并直接解压到插件目录的 `.winc-bin` 中。**不需要手动下载或解压任何压缩包。**

### 方式二：下载 ZIP 手动安装

在仓库的 GitHub **Releases** 页面（不是 Actions 的 Artifacts 页面）下载 `scroll-down-plugin.zip`，然后在 Winc 中从 ZIP 安装即可（Winc 会自动根据清单下载 `main.binaries` 里的程序包）。

> 注意：不要下载 Actions 列表里的 Artifact（`packages.zip` / `zip-windows-x64.zip`），那是 Actions 的外层打包，里面还套着内层 zip；也不要直接把 `scroll-down-windows-x64.zip` 当成插件包安装——它是给 `main.binaries` 用的纯程序压缩包（只有 exe，没有 `plugin.json`）。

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
2. **Word wrap toggle (status bar icon)**: click the word-wrap status icon (`→` / `↵`) to toggle `editor.wordWrap` in your user `config.json`. The plugin does not bind or intercept `Alt+Z` (in VS Code keymap mode, native `Alt+Z` remains Winc's own shortcut). Other settings and comments are preserved. If the wrap layout does not refresh immediately, switching window focus away and back (Alt+Tab) applies it.

### Install from GitHub

During development GitHub Actions builds **Windows x64** binaries on pushes to `main`, publishes them to GitHub Releases, and records their URLs, sizes, and SHA-256 digests in `main.binaries` in `plugins/scroll-down/plugin.json`.

In Winc, open **Settings > Plugins > Install from Git…** and enter:

```text
https://github.com/liuzh-fork/winc-scroll-down
```

Winc downloads the matching archive for your machine, verifies it, and unpacks it into `.winc-bin`. To build locally instead, run `cargo test -p winc-scroll-down` and `cargo build --release -p winc-scroll-down`, and copy the executable into `plugins/scroll-down/.winc-bin/` before installing that folder in Winc.
