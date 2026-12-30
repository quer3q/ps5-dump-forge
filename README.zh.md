<p align="center"><img src="app/src-tauri/icons/128x128@2x.png" width="128" alt="PS5 Dump Forge"></p>

<p align="center" dir="ltr"><a href="README.md">English</a> | <a href="README.ru.md">Русский</a> | <a href="README.zh.md">简体中文</a> | <a href="README.fa.md">فارسی</a></p>

*英文版 [README.md](README.md) 是当前版本，本译文的更新可能滞后。*

PS5 Dump Forge 可在 PS5、Windows、macOS 和 Linux 上运行。它能转换和编辑所有格式的游戏：文件夹、`exfat`、`ffpkg`、`ffpfs`、`ffpfsc` 以及 `FPKG`（`.pkg`）安装包。它还能直接从 `zip`、`7z` 和 `rar` 压缩包读取游戏，并把游戏资源打包成 `zstd` 和 `LZ4` 资源包。

它可以在设备之间传输文件，也可以在游戏从一台设备传到另一台的途中进行转换。界面提供 12 种语言。

| 平台 | 运行环境 | 提供内容 |
|---|---|---|
| **PS5** | 需要 ELF 加载器 | 载荷（`.elf`）；界面可在任意浏览器中打开 |
| **macOS** | 11 或更高版本，Apple Silicon 或 Intel（各有一个 `.dmg`） | 应用 + CLI |
| **Windows** | x86-64 上的 10 或 11，arm64 上的 11 | 应用 + CLI |
| **Linux** | x86-64 或 arm64，glibc 2.35+（如 Ubuntu 22.04+） | 应用（`.AppImage`，免安装）+ 静态 CLI |

## 功能

- **任意来源到任意目标**，流式处理，不生成临时副本，即使来源是 `.ffpfsc` 内部的镜像或压缩包里的游戏也是如此。
- **压缩包作为来源**：只含一个游戏的 `.zip`、`.7z` 或 `.rar`，可以像文件夹一样浏览、转换或打包。
- **打包**：在 **构建**（Build）标签页把游戏资源压缩成 zstd 或 LZ4 资源包，也可以再解包。打包过的游戏和其他游戏一样，可以转换成任何格式。
- **PS4 游戏**：PS4 `.pkg`、文件夹或镜像同样可以作为来源，更新也能合并进对应的游戏（见下文）。
- **存储**（Storage）：用 **文件浏览器**（File explorer）对 PS5、已配对设备或 NAS 上的文件和文件夹进行重命名、移动和删除。
- **安装**（Install）标签页：收集 `.pkg` 安装包，**也包括 PS4 安装包**，确认一次即可全部安装。它可以在 PS5 本机上使用，也可以在电脑上对已配对的 PS5 使用，由该 PS5 通过网络读取安装包。
- **工作台**（Workbench）：**编辑文件**（Edit files）可修改游戏或镜像中的文件，或从任意来源提取部分文件。其他工具有 **游戏检查**（Dump check）、**比较**（Compare）、**语言**（Languages）、**恢复元数据**（Restore metadata）、**制作补丁**（Make patch）、**应用补丁**（Apply patch）和 **DLC 包**（DLC packages）。游戏卡片显示封面、标题、所需固件、向下移植固件（`fakelib/`）、内置 DLC 和 `param.json`，并列出中断任务遗留的 `.part` 文件。
- **连接、传输和即时转换**：通过 **自动发现**（Autodiscovery）找到的另一个 Forge 或 NAS（SMB、FTP、NFS）可以作为来源和输出位置。直接在设备之间转换或复制文件，本机不产生临时副本。
- **附加内容**（Additional content）：DLC 或更新（没有 `eboot.bin`，但有有效的 `param.json`）在各处都会标明，可以编辑，也可以转换成文件夹或调试版 FPKG。
- **速度**：（与激情）。

## PS4 游戏

PS4 `.pkg`，或 PS4 游戏文件夹或镜像（带有 `sce_sys/param.sfo` 的），和 PS5 游戏一样可以作为来源。它可以转换成文件夹、`exfat`、`ffpkg`、`ffpfs` 或 `ffpfsc`，选择 **FPKG** 则用它构建 PS4 安装包（`.pkg`）。PS4 追加内容仍是独立的安装包：用 **安装** 来安装它。资源包、向下移植、AMPR 运行时和 Sony 元数据仅适用于 PS5，PS4 游戏不提供这些选项。

PS4 更新无法单独转换，因为它只包含有改动的文件。请在“构建”的 **应用更新**（Apply update）步骤中，或用工作台的 **应用补丁**，把它合并进游戏的 `.pkg`；“应用补丁”也接受以文件夹形式转储的更新。

## 传输和即时转换

已配对的 Forge（电脑或 PS5）和已保存的 NAS（SMB、FTP 或 NFS）可以像本地文件夹一样作为来源和输出位置。

- **即时转换**：**构建** 从一台设备读取游戏文件夹或镜像，通过网络把新的镜像、文件夹或调试版 FPKG 写到另一台设备上，无需先把游戏复制到本机。镜像先写成 `.part`，再通过网络回读校验，然后重命名到位；文件夹则逐个文件写入。`.pkg` 或压缩包来源必须位于本设备上，PS4 `.pkg` 也只能写到本设备上。
- **传输**（Transfer）标签页的 **文件传输**（File Transfer）把文件和文件夹从任意设备复制到任意其他设备的文件夹中，数据经本机中转。它可以和转换同时运行，每个文件写完后都会检查大小。目标处已有同名项时，只有经您确认才会替换。
- **手机和浏览器**：在网页界面中，**传输** 标签页可以从浏览器所在设备上传文件，或把文件下载到该设备。

## 打包：zstd 和 LZ4 资源包

在 **构建** 标签页中，**打包**（Packs）把游戏资源压缩成 zstd 或 LZ4 资源包（在 **设置**（Settings）中开启 **显示打包选项**（Show packs selection）后显示）。Forge 还会安装一个运行时（ampr-emu-ng，位于 `fakelib/libSceAmpr.sprx`），在游戏运行时由它在主机上读取这些资源包。它适用于任何 PS5 游戏。

## 存储

**存储** 标签页就是一个 **文件浏览器**。它可以在工作台或“构建”中打开游戏，也可以在您确认后删除游戏。

对 `.pkg` 点 **安装**（在文件浏览器中、在传输标签页上，或在“连接”中的已配对 PS5 上），会把它加入 **安装** 标签页。该标签页确认一次即可安装整个列表。

## 编辑游戏

工作台的 **编辑文件** 会列出游戏的文件。您可以重命名或删除它们，并通过 **添加文件**（Add files）、**添加文件夹**（Add folder）或直接拖到列表上来添加文件或文件夹（拖到某个文件夹所在行，就会添加到该文件夹内）。同名文件经您确认后才会被替换。点 **应用**（Apply）之前什么都不会改动：**撤销**（Undo）撤回最后一次更改（一次拖入多个文件算一次更改），**全部放弃**（Discard all）放弃所有更改。新增、替换和重命名的条目会带有标记。

按下“应用”之前，“编辑文件”会说明这些更改将如何写入：

- **原地修改**（In place）：直接写入镜像。`.exfat` 和 `.ffpkg` 接受能放进镜像剩余空间的更改（镜像永远不会变大）。
- **重建**（Rebuild）：在原文件旁写出一个包含您的更改、格式相同的新镜像，校验通过后替换原文件。开启 **保留原文件**（Keep the original）时，它会另存为新文件。
- **直接修改**（Changed directly）：游戏文件夹逐个文件修改，无法回滚。

## 连接

**连接**（Connect）标签页把当前的 Forge 与局域网内的另一个 Forge 配对。可以用 **自动发现** 找到它（每次启动时也会自动运行），或在 **添加设备**（Add a device）下输入它的地址。当两边屏幕显示相同的校验数字后，在另一台设备上允许配对。NAS（SMB、FTP、NFS）以同样的方式保存，只是不需要配对。如果按 IP 保存的 NAS 以相同名称、新地址重新出现，Forge 会更新地址。

已配对和已保存的设备在线时，会在文件选择器中显示为标签页。它们上面的游戏可以转换，它们的文件夹可以接收输出，但 **编辑文件** 只能浏览和提取其中的内容。**文件传输** 可在其中任意设备之间复制文件和文件夹。已配对 PS5 的 **安装 pkg**（Install pkg）把本机上的 `.pkg` 文件添加到该主机的“安装”标签页，由主机通过网络读取。

在桌面应用中，开启“设置”里的 **使用系统文件选择器**（Use the system file picker，默认关闭）后，会改为打开电脑自带的文件对话框。它不显示已配对的设备和已保存的 NAS，要访问它们，请选择 **内置选择器**（Built-in picker）。

在浏览器中，该标签页的二维码可在手机上打开此页面，然后用“文件传输”向提供页面的设备上传文件，或从它下载文件。

在桌面应用中，**PS5 上的 Dump Forge**（Dump Forge on PS5）可一键把 Dump Forge 安装到主机上：输入主机地址，然后按 **安装到 PS5**（Install on PS5）。应用会从 GitHub 下载与自身版本一致的发行版（或最新版），发送给主机的 ELF 加载器，由加载器启动它。主机不需要连接互联网。**发送载荷**（Send a payload）以同样的方式从电脑发送其他任意 ELF 文件。两者都需要一个监听网络的 ELF 加载器（端口 9021）。

## 下载和运行

Releases 页面上的每个下载项都是单个文件，不是压缩包：可以是适用于您的系统和架构（arm64 或 x86-64）的应用，也可以是单独的命令行工具 `ps5-dump-forge-cli-<version>-<os>-<arch>`。无需安装任何东西。除了您要求生成的文件外，应用只会写入自己的 WebView 数据和“连接”的数据（本设备的密钥和已保存的设备）。

应用和主机上的页面每次启动时都会向 GitHub 检查是否有新版本，有则提示更新。**更新**（Update）会原地替换桌面应用并重启它（如果所在文件夹不可写，则改为在浏览器中打开下载链接）。在 PS5 上，它会下载新的载荷并交给 ELF 加载器。

### PS5（已越狱，带 ELF 加载器）

- **加载**：可用任意 ELF 加载器。把 `ps5-dump-forge-<version>-ps5.elf` 发送到 elfldr 的 9021 端口（`nc -w 3 <ps5-ip> 9021 < ps5-dump-forge-<version>-ps5.elf`），或把它写进自动加载器的 `autoload.txt`，或使用桌面应用“连接”标签页中的 **安装到 PS5**。出现通知提示 Dump Forge 已启动后，从它的图标打开即可。
- **用 [ps5-payload-manager](https://github.com/itsPLK/ps5-payload-manager) 保持更新：** 把 `https://github.com/quer3q/ps5-dump-forge/releases/latest/download/payloads.json` 添加为自定义仓库。每个已发布的版本都附带该目录文件（其中有 `.elf` 及其 SHA-256，管理器每次下载都会校验）；`latest` 指向最新的非预发布版本。Dump Forge 自带的 **更新** 不会改动管理器里的那份副本：如果由管理器在开机时加载 Dump Forge，启动的是管理器上次安装的版本，所以也要在管理器里更新它。
- **打开界面**：点 Dump Forge 图标，或在同一网络中的任意浏览器访问 `http://<ps5-ip>:8095`。在主机的浏览器中，用 **L2** / **R2** 切换标签页。

### macOS（11 或更高版本）

打开 `ps5-dump-forge-<version>-macos-arm64.dmg`（Apple Silicon）或 `...-macos-x86-64.dmg`（Intel），把 PS5 Dump Forge 拖到“应用程序”。

该应用只做了 ad-hoc 签名（没有 Apple Developer ID，也未经公证），因此 macOS 会阻止首次启动（提示“PS5 Dump Forge 已损坏”（is damaged）或“无法打开”（cannot be opened））。用下面 **任一** 方法解决：

1. **终端**（Terminal，适用于所有 macOS 版本），执行后双击应用：

   ```sh
   xattr -dr com.apple.quarantine "/Applications/PS5 Dump Forge.app"
   ```

2. **系统设置**（System Settings）。先双击应用一次并关掉警告，然后进入“系统设置”→“隐私与安全性”（Privacy & Security），向下滚动到关于 PS5 Dump Forge 的提示，点 **仍要打开**（Open Anyway）。

### Windows（x86-64 上的 10 或 11，arm64 上的 11）

运行 `ps5-dump-forge-<version>-windows-x86-64.exe` 或 `...-windows-arm64.exe`。它使用 Microsoft Edge WebView2 Runtime，Windows 11 和大多数 Windows 10 电脑已经自带。请把它放在可写入的文件夹中（不要放在 Program Files 或网络共享上）：它会在自身旁边的 `data/webview` 文件夹中保存 WebView 数据。应用未签名，SmartScreen 可能会阻止首次启动：点 **更多信息**（More info），再点 **仍要运行**（Run anyway）。如果 WebView2 缺失或损坏，应用会告诉您怎么处理。

### Linux（x86-64 或 arm64，glibc 2.35 或更高版本，如 Ubuntu 22.04 或更新版本）

执行 `chmod +x ps5-dump-forge-<version>-linux-x86-64.AppImage`（或 `...-linux-arm64.AppImage`），并在可写入的文件夹中运行它；它会在自身旁边的 `data/webview` 文件夹中保存 WebView 数据。如果没有 FUSE 2（`libfuse2`），请加上 `--appimage-extract-and-run` 运行。

### 命令行工具

`ps5-dump-forge-cli-<version>-<os>-<arch>`（Windows 上带 `.exe`）需单独下载；在 macOS 和 Linux 上先对它执行 `chmod +x`。Linux 版是静态链接的，因此也能在 NAS、Alpine 或较旧的 glibc 上运行。`update --install` 会把它替换为最新版本。

它内置了完整的网页界面，适合 NAS 或没有显示器的服务器等场景：运行 `ps5-dump-forge serve --root <folder>`，然后在任意浏览器中打开 `http://<its-ip>:8095`。`--root` 指定文件浏览的起始文件夹（可重复使用以添加多个），`--port` 用来更改端口。它没有密码，因此同一网络中的任何人都可以使用。

示例（已重命名为 `ps5-dump-forge`）：

```sh
./ps5-dump-forge inspect PPSA01234.exfat
./ps5-dump-forge convert ~/Games/PPSA01234 --to ffpkg      # folder | exfat | ffpkg | ffpfs | ffpfsc | pkg (debug FPKG)
./ps5-dump-forge convert ~/Games/PPSA01234 --to ffpfsc --inner ffpkg   # inner: ffpkg (default) | exfat | ffpfs
./ps5-dump-forge convert ~/Games/PPSA01234 --to ffpfsc --level 6        # zlib level 0 (store) .. 9 (smallest), default 6
./ps5-dump-forge convert ~/Games/PPSA01234 --to pkg --kraken fast       # smallest (default; fast on the PS5) | balanced | fast | stored
./ps5-dump-forge convert ~/Games/PPSA01234 --to exfat --full-verify     # check every byte, not a sample
./ps5-dump-forge convert Game.part1.rar --to ffpkg --password-stdin     # archive source; password from stdin
./ps5-dump-forge convert CUSA01234-update.pkg --patch-base CUSA01234.pkg --to pkg   # a PS4 update merged into its game
```

## 从源码构建

需要 Rust（版本由 `rust-toolchain.toml` 固定，rustup 会自动选用）和 Node.js：

```sh
cargo test --workspace --release
cd app && npm ci && npm run tauri dev
```

在 Linux 上，应用还需要 Tauri 的 WebKitGTK 构建依赖（以下是 Debian/Ubuntu 软件包名，与 CI 安装的一致）：

```sh
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev patchelf file
```

PS5 载荷用 `ps5/build.sh` 在 Docker 中构建（任何装有 Docker 和 Node 的 macOS 或 Linux 主机都可以）；其余相关命令见 [ps5/README.md](ps5/README.md)。

目录结构和格式规则见 [AGENTS.md](AGENTS.md)，UI 设计系统见 [DESIGN.md](DESIGN.md)。

## 致谢

非常感谢 **[PhantomPtr](https://github.com/phantomptr)** 带来的 **[ps5upload](https://github.com/phantomptr/ps5upload)**。本项目是以它的 Rust 引擎为参考实现学习 PS5 格式的：FPKG 安装包的构建器和读取器（PFS、PFSC、Kraken、CNT/FIH、PlayGo、调试许可证），以及 exFAT 和 UFS2 读取器。它的 crate 已 vendor 到本仓库中（`vendor/`，v13.1.18）。

非常感谢 **[ShadowMountPlus](https://github.com/drakmor/ShadowMountPlus)** 的作者 **[drakmor](https://github.com/drakmor)**：本工具写出的镜像正是供它挂载的，他也在开发过程中提供了帮助。`.exfat`/`.ffpkg` 写入器的大小计算和布局规则遵循他的镜像构建脚本（`mkexfat_macos.sh` 等）；此外还要感谢 SMP 的 README 和发行说明中的格式指南，以及让调试版 `.pkg` 得以安装的 ppr-patch。

再次感谢 **[drakmor](https://github.com/drakmor)** 的 **[ampr_emu](https://github.com/drakmor/ampr_emu)**（GPL-3.0-or-later），是这个运行时最先让 LZ4 资源包得以运行。Forge 现在内置的是它的 Rust 复刻版（fork）**[ampr-emu-ng](https://github.com/quer3q/ampr-emu-ng)**（v0.5.4，源码归档位于 `vendor/ampr-emu-ng/`），它能读取 zstd 和 LZ4 两种资源包。Nazky 的 **[Lazy_AMPR](https://github.com/Nazky/Lazy_AMPR)** 是打包策略的参考（未采用其代码）。LZ4 库以及编译进 ampr-emu-ng 的各组件的许可证见 `THIRD-PARTY-NOTICES.md`。

感谢 **[Xxcco](https://github.com/Xxcco)** 设计的徽标。

其他参考来源的致谢见 `THIRD-PARTY-NOTICES.md`。

## 许可证

GPL-3.0-or-later。见 `LICENSE`。
