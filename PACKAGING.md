# Packaging

> **Planned:** packaging is phase 4. No scripts or configuration exist yet, and nothing here has been run.

## Formats

| Target | Format | Tool | mpv and ffmpeg | Status |
|---|---|---|---|---|
| Arch Linux x64 | pacman package | `makepkg` | System packages | Planned |
| Linux x64 | AppImage | `linuxdeploy` | Bundled | Planned |
| Windows x64 | Installer | Undecided; Inno Setup recommended (alternatives: NSIS, WiX) | Bundled | Planned |

## Before You Package

1. Make a release build on the target OS as described in [BUILD.md](BUILD.md#release-build).
2. Bump the version in `Cargo.toml`, and in the `PKGBUILD` and installer script if they do not read it from there.
3. For the bundled formats, get pinned mpv and ffmpeg builds (see "Bundled Binaries").

## Package

### pacman package

Planned: a `PKGBUILD` with `depends=('mpv' 'ffmpeg')`, plus any other libraries the binary links to, and `license=('GPL-3.0-or-later')`. From its folder:

```bash
makepkg -s
```

Output: `vix-<version>-<release>-x86_64.pkg.tar.zst`

### AppImage

Planned: use [linuxdeploy](https://github.com/linuxdeploy/linuxdeploy) to bundle the `vix` binary, libmpv, `ffmpeg`, `ffprobe` and their libraries.

- Build on the oldest distribution you intend to support. Bundled programs will not run on systems with an older glibc.
- Do not bundle OpenGL, NVIDIA or VAAPI drivers. They must come from the host.

### Windows installer

Planned: require Windows 11 24H2 (build 26100) or newer, and install `vix.exe`, `libmpv-2.dll`, `ffmpeg.exe`, `ffprobe.exe`, any DLLs they need, and the license texts. Vix must use the bundled `ffmpeg` and `ffprobe`, not whatever is on `PATH`.

## Bundled Binaries

- Use GPL ffmpeg builds, not `nonfree` ones, which cannot be redistributed. LGPL builds lack libx264 and libx265.
- Candidate sources: [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) (`gpl` variant, from a release branch) and [zhongfly/mpv-winbuild](https://github.com/zhongfly/mpv-winbuild).
- Pin exact builds and record their SHA-256 checksums. Keep your own copy: both projects delete old builds (zhongfly after 30 days; BtbN after 14 daily builds, with month-end builds kept two years).
- Bundling GPL programs means also providing their license texts and matching source code. Confirm how each release does this before publishing it.

## Signing

Releases are not signed for now. Windows may show a SmartScreen warning when users run the installer.

## Verify the Package

1. Install or run the package on a clean machine or VM. For the bundled formats, it must have no mpv or ffmpeg installed.
2. Launch Vix, confirm the version, play a video and export once from each tool. On Linux, do this on both Wayland and X11.
3. Confirm GPU encoders appear only where they work, and that CPU encoding works without a supported GPU.
4. Uninstall and confirm no program files are left behind.

## Distribution

Undecided (for example GitHub Releases, or the AUR for the pacman package). Producing a package does not authorize publishing it; publish only when the user asks.
