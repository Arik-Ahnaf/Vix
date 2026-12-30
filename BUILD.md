# Build

> **Planned:** there is no `Cargo.toml` yet. No command here has been run for this project. Remove this note once the Linux build works.

## Prerequisites

| Tool | Version | Arch Linux | Windows |
|---|---|---|---|
| Rust | stable, 1.95+ | `rustup` package, or <https://rustup.rs> | <https://rustup.rs>, MSVC toolchain |
| C linker | | `base-devel` | Visual Studio Build Tools, "Desktop development with C++" |
| libmpv | mpv 0.35+ (libmpv API 2.0) | `mpv` package | libmpv development archive (see below) |
| ffmpeg, ffprobe | TBD | `ffmpeg` package | GPL build with both programs on `PATH` |

Arch Linux:

```bash
sudo pacman -S --needed base-devel rustup mpv ffmpeg
rustup default stable
```

### libmpv on Windows

The `libmpv2` crate links against a library named `mpv`, so the MSVC linker needs `mpv.lib`, and the app needs `libmpv-2.dll` at run time.

1. Download an x86_64 `mpv-dev` archive from [zhongfly/mpv-winbuild](https://github.com/zhongfly/mpv-winbuild/releases) or [shinchiro's builds](https://sourceforge.net/projects/mpv-player-windows/files/).
2. If it has no `mpv.lib`, generate one from the DLL's exports with `dumpbin /exports` and `lib /def:mpv.def /out:mpv.lib /machine:x64`. The `LIBRARY` line in `mpv.def` must name `libmpv-2.dll`.
3. Add the folder containing `mpv.lib` to the `LIB` environment variable before building.
4. Put `libmpv-2.dll` next to the built `.exe` or on `PATH`.

Do not commit these binaries.

## Setup

Planned, from the project root:

```bash
git clone https://github.com/Arik-Ahnaf/Vix.git && cd Vix
cargo fetch
```

Local secrets go in `.env`, which git ignores. Never commit it.

## Run in Development

Planned:

```bash
cargo run
```

On Linux, test both display servers. To force X11 (XWayland) from a Wayland session:

```bash
env -u WAYLAND_DISPLAY cargo run
```

## Checks

Planned:

| Check | Command |
|---|---|
| Format | `cargo fmt --check` |
| Lint | `cargo clippy --all-targets -- -D warnings` |
| Test | `cargo test` |
| Windows type-check | `cargo check --target x86_64-pc-windows-msvc` |

### Required test cases

Timeline and ffmpeg command building should be covered by unit tests. Cases that need real media, a GPU or a display need integration or manual tests.

- `Q`/`W`, handles, split, delete and undo/redo give the correct segments, including at the start, end and exactly on a cut
- Exact export matches the timeline duration within one frame
- Lossless export does not re-encode and stays in A/V sync
- Target-size output does not exceed the limit
- Full and clipped audio have the correct duration
- Files with no audio, several audio tracks, variable frame rate, rotation metadata, or spaces and Unicode in the path
- Cancel, corrupt input, full disk and missing ffmpeg fail cleanly
- GPU encoder missing or failing falls back to CPU
- App launches, plays and exports on Windows and Arch (Wayland and X11). Windows is covered by the check before release

## Release Build

Planned:

```bash
cargo build --release
```

Output: `target/release/vix` (Linux) or `target\release\vix.exe` (Windows)

## Building for Another Platform

Development happens on Linux. Windows release builds are made natively on the user's Windows partition.

**During development (Linux):** write the Windows code alongside the Linux code and type-check it. This needs no Windows libraries, but it does not link, run or test anything:

```bash
rustup target add x86_64-pc-windows-msvc
cargo check --target x86_64-pc-windows-msvc
```

The command was tried on Linux with an empty app using eframe 0.38.1 (`glow`) and `libmpv2` 7, and passed. A dependency that compiles C code may break it.

**Before release (Windows):** the user boots the Windows partition for the full check: build, run the tests, then test playback, export from each tool, and GPU encoding.

For installers, bundles, and releases, see [PACKAGING.md](PACKAGING.md).
