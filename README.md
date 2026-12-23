<p align="center"><img src="app/src-tauri/icons/128x128@2x.png" width="128" alt="PS5 Dump Forge"></p>

<p align="center" dir="ltr">🇬🇧 <a href="README.md">English</a> | 🇮🇷 <a href="README.fa.md">فارسی</a></p>

Runs on PS5, Windows, macOS, Linux and Android, and converts and edits every format: game `folders`, `exfat`, `ffpkg`, `ffpfs`,
`ffpfsc` and `FPKG (pkg)` packages, straight from `zip`, `7z` and `rar` too, and packs games into `zstd` and `LZ4` asset packs.

It also transfers files and converts on the fly between devices on every platform, and its interface is translated into 12 languages.

| Platform | Runs on | You get |
|---|---|---|
| **PS5** | With an ELF loader | The payload (`.elf`); the UI opens in any browser |
| **macOS** | 11 or later, Apple Silicon or Intel (a `.dmg` for each) | App + CLI |
| **Windows** | 10 or 11 on x86-64, 11 on arm64 | App + CLI |
| **Linux** | x86-64 or arm64, glibc 2.35+ (e.g. Ubuntu 22.04+) | App (`.AppImage`, no install) + static CLI |
| **Android** | Android 8.0 to 17, `arm64-v8a` or `armeabi-v7a` | App (`.apk`) |

## Features

- **Any source to any target**, streamed straight through without a temporary copy, even for the image inside a `.ffpfsc` or a game in an archive.
- **Archives as sources**: a `.zip`, `.7z` or `.rar` holding one game is browsed, converted or packed like a folder.
- **Pack**: compress a game's assets into zstd packs or LZ4 packs on the **Build** tab, and unpack them again; a packed game converts to any format like any other.
- **PS4 games**: a PS4 fake `.pkg`, folder or image is a source too, and an update merges into its game (see below).
- **Storage**: a **File explorer** to rename, move and delete files and folders (on a computer, a paired PS5's or a NAS's too).
- **Install tab**: collects `.pkg` packages, **PS4 packages too**, and installs them all after one confirmation, on the PS5 itself or, from a computer, on a paired PS5 that reads them over the network.
- **Workbench**: **Edit files** of a game or image (browse, rename, delete, add or replace files and folders, then apply the changes in place or by rebuilding the image; extract files and folders from any source), plus **Dump check**, **Compare**, **Languages**, **Restore metadata**, **Make patch**, **Apply patch** and **DLC packages**. The game card shows the cover, title, required firmware, backport firmware (`fakelib/`), embedded DLC and `param.json`; leftover `.part` files from interrupted jobs are listed under it when there are any.
- **Connect, transfers and on-the-fly conversion**: another Forge or a NAS (SMB, FTP, NFS), found by **Autodiscovery**, is a source and an output. Convert straight between devices or copy files; nothing is staged on this device.
- **Additional content**: a DLC or an update (no `eboot.bin`, a valid `param.json`) is labelled everywhere, editable, and packs into a debug FPKG.
- **Fast**: (and furious).

## PS4 games

A PS4 fake `.pkg`, or a PS4 game folder or image (one with `sce_sys/param.sfo`), is a source like a PS5 game.
It converts into a folder, `exfat`, `ffpkg`, `ffpfs` or `ffpfsc`, and **FPKG** builds a PS4 fake package
from it. An update package is merged into its game on Build's **Apply update** step (or Workbench's **Apply
patch**); it isn't converted alone, since it holds only the files it changed. A PS4 add-on stays its own
package: install it with **Install**. Packs, backport, the AMPR runtime and Sony metadata are PS5 only and
aren't offered for a PS4 game.

## Transfers and on-the-fly conversion

A paired Forge (a computer or a PS5) and a saved NAS (SMB, FTP or NFS) are sources and outputs like a local
folder.

- **On-the-fly conversion**: Convert reads a game folder or image on one device and writes the new image or
  folder onto another, streamed over the network: nothing is copied to this device first, a debug FPKG
  included. An image is written as a `.part`, read back over the network to verify it, then renamed into
  place; a folder is written file by file. A `.pkg` or an archive source has to be on this device.
- **File Transfer** (the Transfer tab) copies files and folders from any device to a folder on any other, a peer-to-peer
  copy relayed through this one. It runs beside a conversion, and every file is checked by its size
  when it lands. A name already there is replaced only once you confirm.
- **Phones and browsers**: in the web UI, File Transfer uploads files from the browser's device or downloads one
  to it.

## Pack: zstd and LZ4 asset packs

On the **Build** tab, **Packs** compresses a game's assets into zstd or LZ4 packs that the runtime Forge installs at
`fakelib/libSceAmpr.sprx` (ampr-emu-ng) reads back on the console while the game runs. It works for any game.

## Storage

The **Storage** tab is a **File explorer**: it opens a game in Workbench or Build and deletes one after you confirm.

**Install** on a `.pkg` (in the File explorer, on the Transfer tab or on a paired PS5 in Connect) adds it to the
**Install** tab. That tab installs the whole list after one confirmation.

## Editing a game

Workbench's **Edit files** lists a game's files. Rename or delete them, and add files or folders with **Add files**,
**Add folder**, or by dragging them onto the list (onto a folder's row to add them inside it).
A file of the same name is replaced once you confirm. Nothing changes until **Apply**: **Undo** takes back the
last change (a drop of several files is one) and **Discard all** drops them all. New, replaced and renamed entries are badged.

Before you press Apply, Edit files says how the changes will go in:

- **In place**: written straight into the image. `.exfat` and `.ffpkg` take any change that fits the image's
  free space (an image never grows).
- **Rebuild**: a new image of the same format is written beside the original from the original plus your
  changes, verified, then put in its place.
- **Changed directly**: a game folder is changed file by file, with no way to roll back.

## Connect

The **Connect** tab pairs this Forge with another one on the local network (**Autodiscovery**, which also runs
at every start, or an address under **Add a device**), and you allow it on the other device when both screens
show the same check number. A NAS (SMB, FTP, NFS) is saved the same way; one saved by IP that comes back on a new
address under the same name moves there by itself. While online, paired and saved devices are tabs in the file pickers:
their games are converted and their folders take outputs, but in Edit they are only browsed and extracted from.
**File Transfer** copies files and folders between any of them. A paired PS5's **Install pkg** adds `.pkg` files
from this computer to the Install tab for that console, which reads them over the network. In a browser, the tab's QR code opens the page
on a phone, and File Transfer can upload to or download from the device serving the page.

In the desktop app, **Dump Forge on PS5** installs Dump Forge on a console in one click: type its address and press
**Install on PS5**, and the app downloads the release matching it (or the latest) from GitHub and sends it to the
console's ELF loader, which starts it (the console needs no internet). **Send a payload** sends any other ELF
file from the computer the same way. Both need an ELF loader that listens on the network (port 9021).

## Download and run

Every download on the Releases page is one file, no archive: the app for your system and arch (arm64 or
x86-64), or the bare command-line tool `ps5-dump-forge-cli-<version>-<os>-<arch>`. There is nothing to install,
and the app writes only its own WebView data. At every start the app and the console's page check GitHub for a
newer release and offer it: **Update** replaces the desktop app in place and restarts it (in a folder it can't
write to, it opens the download in the browser instead); on the PS5 it downloads the new payload and hands it to
the ELF loader.

### PS5 (jailbroken, with an ELF loader)

- **Load it** with any ELF loader: send `ps5-dump-forge-<version>-ps5.elf` to elfldr's port 9021
  (`nc -w 3 <ps5-ip> 9021 < ps5-dump-forge-<version>-ps5.elf`), or list it in an autoloader's
  `autoload.txt`, or use **Install on PS5** in the desktop app's Connect tab. A notification says Dump Forge is
  launched; open it from its icon.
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
missing or broken, the app says what to do instead of showing a blank window.

### Android (8.0 to 17, `arm64-v8a` or `armeabi-v7a`)

Install `ps5-dump-forge-<version>-android-arm64-v8a.apk` (nearly every phone and tablet since 2017), or
`...-android-armeabi-v7a.apk` on a 32-bit device; Android asks you to allow installs from your browser or
file manager.

- On the first start allow **All files access**: the app reads and writes dumps anywhere in the shared
  storage, on an SD card or a USB drive. On Android 17 also allow **Nearby devices**, or Connect, a NAS and
  the PS5 can't be reached.
- A job goes on with the screen off and shows a notification. Swiping the app out of the recent apps ends it
  and the job.
- A full game needs as much free space as on a computer. An SD card formatted FAT32 holds no file over 4 GiB:
  use exFAT.
- The app tells you about a newer release and opens its `.apk` in the browser. If Android refuses a newer `.apk` because its signature differs, uninstall the
  old one first (your dumps stay; paired devices and saved NAS are forgotten).

### Linux (x86-64 or arm64, glibc 2.35 or later, e.g. Ubuntu 22.04 or newer)

`chmod +x ps5-dump-forge-<version>-linux-x86-64.AppImage` (or `...-linux-arm64.AppImage`) and run it from a
folder you can write to; it keeps its WebView data in `data/` beside itself. Without FUSE 2 (`libfuse2`), run it
with `--appimage-extract-and-run`.

### Command-line tool

`ps5-dump-forge-cli-<version>-<os>-<arch>` (`.exe` on Windows) is its own download; `chmod +x` it on macOS and
Linux. The Linux one is static, so it also runs on a NAS, Alpine or an older glibc. `update --install` replaces
it with the newest release. Examples (renamed to `ps5-dump-forge`):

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

Rust (the release `rust-toolchain.toml` pins; rustup picks it up) and Node.js:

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

<p align="center" dir="ltr">🇬🇧 <a href="README.md">English</a> | 🇮🇷 <a href="README.fa.md">فارسی</a></p>
