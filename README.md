<p align="center"><img src="app/src-tauri/icons/128x128@2x.png" width="128" alt="PS5 Dump Forge"></p>

<p align="center" dir="ltr"><a href="README.md">English</a> | <a href="README.ru.md">Русский</a> | <a href="README.zh.md">简体中文</a> | <a href="README.fa.md">فارسی</a></p>

PS5 Dump Forge runs on PS5, Windows, macOS and Linux. It converts and edits games in every format: folders, `exfat`,
`ffpkg`, `ffpfs`, `ffpfsc` and `FPKG` (`.pkg`) packages. It also reads games straight from `zip`, `7z` and `rar`
archives, and packs a game's assets into `zstd` and `LZ4` packs.

It transfers files between devices and can convert a game on the way from one to another. The interface is available
in 12 languages.

| Platform | Runs on | You get |
|---|---|---|
| **PS5** | With an ELF loader | The payload (`.elf`); the UI opens in any browser |
| **macOS** | 11 or later, Apple Silicon or Intel (a `.dmg` for each) | App + CLI |
| **Windows** | 10 or 11 on x86-64, 11 on arm64 | App + CLI |
| **Linux** | x86-64 or arm64, glibc 2.35+ (e.g. Ubuntu 22.04+) | App (`.AppImage`, no install) + static CLI |

## Features

- **Any source to any target**, streamed without a temporary copy, even for the image inside a `.ffpfsc` or a game in an archive.
- **Archives as sources**: a `.zip`, `.7z` or `.rar` holding one game is browsed, converted or packed like a folder.
- **Pack**: compress a game's assets into zstd or LZ4 packs on the **Build** tab, and unpack them again. A packed game converts to any format, like any other.
- **PS4 games**: a PS4 `.pkg`, folder or image is a source too, and an update merges into its game (see below).
- **Storage**: a **File explorer** to rename, move and delete files and folders on the PS5, a paired device or a NAS.
- **Install tab**: collects `.pkg` packages, **PS4 packages too**, and installs them all after one confirmation. It works on the PS5 itself, or from a computer on a paired PS5, which reads the packages over the network.
- **Workbench**: **Edit files** changes the files of a game or image, or extracts some from any source. The other tools are **Dump check**, **Compare**, **Languages**, **Restore metadata**, **Make patch**, **Apply patch** and **DLC packages**. The game card shows the cover, title, required firmware, backport firmware (`fakelib/`), embedded DLC and `param.json`, and lists `.part` files left by interrupted jobs.
- **Connect, transfers and on-the-fly conversion**: another Forge or a NAS (SMB, FTP, NFS), found by **Autodiscovery**, is a source and an output. Convert straight between devices or copy files, with no temporary copy on this one.
- **Additional content**: a DLC or an update (no `eboot.bin`, a valid `param.json`) is labelled everywhere, can be edited, and converts into a folder or a debug FPKG.
- **Fast**: (and furious).

## PS4 games

A PS4 `.pkg`, or a PS4 game folder or image (one with `sce_sys/param.sfo`), is a source like a PS5 game.
It converts into a folder, `exfat`, `ffpkg`, `ffpfs` or `ffpfsc`, and **FPKG** builds a PS4 package (`.pkg`)
from it. A PS4 add-on stays its own package: install it with **Install**. Packs, backport, the AMPR runtime and
Sony metadata are PS5 only and aren't offered for a PS4 game.

A PS4 update can't be converted alone, since it holds only the files it changed. Merge it into its game's `.pkg` on
Build's **Apply update** step or with Workbench's **Apply patch**, which also takes an update dumped as a folder.

## Transfers and on-the-fly conversion

A paired Forge (a computer or a PS5) and a saved NAS (SMB, FTP or NFS) are sources and outputs like a local
folder.

- **On-the-fly conversion**: **Build** reads a game folder or image on one device and writes the new image, folder
  or debug FPKG onto another over the network, without copying the game to this device first. An image is
  written as a `.part`, read back over the network to verify it, then renamed into place; a folder is written
  file by file. A `.pkg` or an archive source has to be on this device, and a PS4 `.pkg` is written only here.
- **File Transfer** (the **Transfer** tab) copies files and folders from any device to a folder on any other,
  relayed through this one. It can run beside a conversion, and every file's size is checked when it lands. A
  name already there is replaced only once you confirm.
- **Phones and browsers**: in the web UI, the **Transfer** tab uploads files from the browser's device or downloads
  files to it.

## Pack: zstd and LZ4 asset packs

On the **Build** tab, **Packs** compresses a game's assets into zstd or LZ4 packs. It is hidden until
you turn on **Show packs selection** in Settings. Forge also installs a runtime
(ampr-emu-ng, at `fakelib/libSceAmpr.sprx`) that reads them on the console while the game runs. It works for any PS5
game.

## Storage

The **Storage** tab is a **File explorer**. It opens a game in Workbench or Build, and deletes one after you confirm.

**Install** on a `.pkg` (in the File explorer, on the Transfer tab or on a paired PS5 in Connect) adds it to the
**Install** tab. That tab installs the whole list after one confirmation.

## Editing a game

Workbench's **Edit files** lists a game's files. Rename or delete them, and add files or folders with **Add files**,
**Add folder**, or by dragging them onto the list (onto a folder's row to add them inside it).
A file of the same name is replaced once you confirm. Nothing changes until **Apply**: **Undo** takes back the
last change (a drop of several files counts as one) and **Discard all** drops them all. New, replaced and renamed
entries get a badge.

Before you press Apply, Edit files says how the changes will go in:

- **In place**: written straight into the image. `.exfat` and `.ffpkg` take changes that fit the image's
  free space (an image never grows).
- **Rebuild**: a new image of the same format, with your changes, is written beside the original and verified,
  then replaces it. With **Keep the original** on, it is saved as a new file instead.
- **Changed directly**: a game folder is changed file by file, with no way to roll back.

## Connect

The **Connect** tab pairs this Forge with another one on the local network. **Autodiscovery** finds it (it also
runs at every start), or you type its address under **Add a device**. Then allow the pairing on the other device
once both screens show the same check number. A NAS (SMB, FTP, NFS) is saved the same way, without pairing. If a
NAS saved by its IP comes back under the same name with a new address, Forge updates the address.

While online, paired and saved devices are tabs in the file pickers. Their games can be converted and their folders
can take outputs, but **Edit files** only browses them and extracts from them. **File Transfer** copies files and
folders between any of them. A paired PS5's **Install pkg** adds `.pkg` files from this computer to the Install tab
for that console, which reads them over the network.

In the desktop app, **Use the system file picker** in Settings (off by default) opens the computer's own file dialog
instead. That dialog can't show paired devices or a saved NAS, so choose **Built-in picker** to reach them.

In a browser, the tab's QR code opens the page on a phone, where File Transfer can upload to or download from the
device serving the page.

In the desktop app, **Dump Forge on PS5** installs Dump Forge on a console in one click: type its address and press
**Install on PS5**. The app downloads the release that matches its own version (or the latest) from GitHub and
sends it to the console's ELF loader, which starts it. The console needs no internet. **Send a payload** sends any
other ELF file from the computer the same way. Both need an ELF loader that listens on the network (port 9021).

## Download and run

Every download on the Releases page is one file, no archive: the app for your system and arch (arm64 or
x86-64), or the bare command-line tool `ps5-dump-forge-cli-<version>-<os>-<arch>`. There is nothing to install.
Besides the files you ask for, the app writes only its WebView data and Connect's data (this device's key and the
saved devices).

At every start the app and the console's page check GitHub for a newer release and offer it. **Update** replaces
the desktop app in place and restarts it (in a folder it can't write to, it opens the download in the browser
instead). On the PS5 it downloads the new payload and hands it to the ELF loader.

### PS5 (jailbroken, with an ELF loader)

- **Load it** with any ELF loader: send `ps5-dump-forge-<version>-ps5.elf` to elfldr's port 9021
  (`nc -w 3 <ps5-ip> 9021 < ps5-dump-forge-<version>-ps5.elf`), or list it in an autoloader's
  `autoload.txt`, or use **Install on PS5** in the desktop app's Connect tab. A notification says Dump Forge is
  launched; then open it from its icon.
- **Keep it updated with [ps5-payload-manager](https://github.com/itsPLK/ps5-payload-manager):** add
  `https://github.com/quer3q/ps5-dump-forge/releases/latest/download/payloads.json` as a custom
  repository. Each published release carries that catalog (the `.elf` and its SHA-256, which the manager checks
  on every download); `latest` is the newest release that isn't a pre-release.
  Dump Forge's own **Update** doesn't change the manager's copy: if the manager loads Dump Forge at boot, it
  starts the version the manager last installed, so update it in the manager too.
- **Open the UI** from the Dump Forge icon, or in any browser on the same network:
  `http://<ps5-ip>:8095`. In the console's browser, **L2** / **R2** switch tabs.

### macOS (11 or later)

Open `ps5-dump-forge-<version>-macos-arm64.dmg` (Apple Silicon) or `...-macos-x86-64.dmg` (Intel) and drag
PS5 Dump Forge to Applications.

The app is ad-hoc signed only (no Apple Developer ID, not notarized), so macOS blocks the first launch ("PS5
Dump Forge is damaged" or "cannot be opened"). Use **one** of these:

1. **Terminal** (every macOS version), then double-click the app:

   ```sh
   xattr -dr com.apple.quarantine "/Applications/PS5 Dump Forge.app"
   ```

2. **System Settings.** Double-click the app once and dismiss the warning, then in System Settings → Privacy
   & Security, scroll down to the message about PS5 Dump Forge and click **Open Anyway**.

### Windows (10 or 11 on x86-64, 11 on arm64)

Run `ps5-dump-forge-<version>-windows-x86-64.exe` or `...-windows-arm64.exe`. It uses the Microsoft Edge WebView2
Runtime, which Windows 11 and most Windows 10 PCs already have. Keep it in a folder you can write to (not
Program Files, not a network share): it keeps its WebView data in a `data/webview` folder beside itself. The app
is unsigned, so SmartScreen may block the first launch: click **More info**, then **Run anyway**. If WebView2 is
missing or broken, the app tells you what to do.

### Linux (x86-64 or arm64, glibc 2.35 or later, e.g. Ubuntu 22.04 or newer)

`chmod +x ps5-dump-forge-<version>-linux-x86-64.AppImage` (or `...-linux-arm64.AppImage`) and run it from a
folder you can write to; it keeps its WebView data in a `data/webview` folder beside itself. Without FUSE 2
(`libfuse2`), run it with `--appimage-extract-and-run`.

### Command-line tool

`ps5-dump-forge-cli-<version>-<os>-<arch>` (`.exe` on Windows) is its own download; `chmod +x` it on macOS and
Linux. The Linux one is static, so it also runs on a NAS, Alpine or an older glibc. `update --install` replaces
it with the newest release.

It has the full web UI built in, for example for a NAS or a server without a screen: run
`ps5-dump-forge serve --root <folder>` and open `http://<its-ip>:8095` in any browser. `--root` is the folder the file
browser starts in (repeat it for more), and `--port` changes the port. There is no password, so anyone on the network
can use it.

Examples (renamed to `ps5-dump-forge`):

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

## Build

You need Rust (the version pinned in `rust-toolchain.toml`; rustup picks it up) and Node.js:

```sh
cargo test --workspace --release
cd app && npm ci && npm run tauri dev
```

On Linux the app also needs Tauri's WebKitGTK build dependencies (Debian/Ubuntu package names, as CI
installs them):

```sh
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev patchelf file
```

The PS5 payload builds in Docker (any macOS or Linux host with Docker and Node) with `ps5/build.sh`; the
rest of its commands are in [ps5/README.md](ps5/README.md).

See [AGENTS.md](AGENTS.md) for the layout and the format rules, and [DESIGN.md](DESIGN.md) for the UI design
system.

## Thanks

Big thanks to **[PhantomPtr](https://github.com/phantomptr)** for
**[ps5upload](https://github.com/phantomptr/ps5upload)**. Its Rust engine is the reference implementation this
project learned the PS5 formats from: the FPKG package builder and reader (PFS, PFSC, Kraken, CNT/FIH,
PlayGo, debug license), and the exFAT and UFS2 readers. Its crates are vendored here (`vendor/`, v13.1.18).

Big thanks to **[drakmor](https://github.com/drakmor)**, author of
**[ShadowMountPlus](https://github.com/drakmor/ShadowMountPlus)**, for the mount side this tool writes for and
for help along the way: the image-building scripts (`mkexfat_macos.sh` and friends) whose sizing and layout
rules the `.exfat`/`.ffpkg` writers follow, the format guidance in SMP's README and release notes, and ppr-patch,
which makes debug `.pkg` installs possible.

Thanks again to **[drakmor](https://github.com/drakmor)** for **[ampr_emu](https://github.com/drakmor/ampr_emu)**
(GPL-3.0-or-later), the runtime that first made LZ4 asset packs work. Forge now bundles its Rust fork,
**[ampr-emu-ng](https://github.com/quer3q/ampr-emu-ng)** (v0.5.4, with its source archive in
`vendor/ampr-emu-ng/`), which reads both zstd and LZ4 packs. **[Lazy_AMPR](https://github.com/Nazky/Lazy_AMPR)**
by Nazky was a reference for the packing strategy (no code taken). The licences of the LZ4 library and of
what ampr-emu-ng compiles in are in `THIRD-PARTY-NOTICES.md`.

Thanks to **[Xxcco](https://github.com/Xxcco)** for the logo.

Credits for other references are in `THIRD-PARTY-NOTICES.md`.

## License

GPL-3.0-or-later. See `LICENSE`.
