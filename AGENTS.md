# Vix

## General Description

Vix is a light, fast desktop video tool written in Rust for Windows and Arch Linux. It has three tools: Cutter, Compressor and Audio Extractor. It is deliberately not a full editor: no effects, titles or multi-track. License: GPL-3.0-or-later.

**Status:** the editor page exists as UI only, with sample data and no video backend. Items marked "(planned)" are not set up.

## Target OS / Browser

| Target | Minimum version | Architecture | Notes |
|---|---|---|---|
| Windows | 11 24H2 | x64 | AMD and NVIDIA GPU encoding |
| Arch Linux | Rolling, current packages | x64 | Must work on both Wayland and X11 |

The AppImage may run on other distributions, but only Arch is a supported target.

## Tech Stack

Versions are the current releases on crates.io as of 2026-12-30. `Cargo.toml` is the source of truth.

| Area | Choice | Version |
|---|---|---|
| Language | Rust | stable, 1.95+ (required by eframe 0.38.1) |
| UI | egui / eframe with the `glow` (OpenGL) renderer, not wgpu | 0.38 |
| Preview | libmpv through the `libmpv2` crate, drawn with mpv's OpenGL render API | crate 7.0 (planned); mpv 0.35+ |
| Cut preview | mpv EDL (`edl://`), with no preview rendering | |
| Export and probing | `ffmpeg` / `ffprobe` as child processes | minimum version TBD |
| GPU encoding | NVENC (both OSes), AMF (AMD, Windows), VAAPI (AMD, Linux) | |
| Build tool | cargo | bundled with Rust |
| Testing | `cargo test` | |
| Packaging | pacman package, AppImage, Windows installer | see [PACKAGING.md](PACKAGING.md) |

eframe enables `wgpu` by default. Set `default-features = false` and enable `glow`, `wayland`, `x11` and the other features needed explicitly.

## Important Behaviors

### General

- Each tool accepts one file at a time. No batch or queue.
- Never modify or overwrite the source file.
- Run exports off the UI thread, with progress and cancel. Delete partial output on cancel or failure.

### Cutter

- Single-track timeline with full playback, audio and scrubbing.
- Split at playhead, and delete a segment to remove a middle section.
- Drag handles on segment ends to adjust them.
- `Q`: ripple trim from the previous cut to the playhead.
- `W`: ripple trim from the playhead to the next cut.
- All trims and deletes close the gap. Undo/redo covers every edit.
- The user picks the export mode each time:
  - **Lossless** (default): stream copy. Show keyframes on the timeline and warn when a cut will shift.
  - **Exact**: re-encode, frame-accurate.

### Compressor

- Modes: target file size, or quality preset (small / balanced / high).
- Optional resolution and FPS reduction. Never upscale.
- Target size defaults to two-pass CPU encoding.
- Offer only GPU encoders that pass a short test encode. Fall back to CPU.

### Audio Extractor

- Range: full file, or only the segments kept in the Cutter.
- Formats: copy original, MP3, WAV, FLAC, Opus.
- Let the user choose when there are several audio tracks.

### Architecture

- Keep timeline logic and ffmpeg command building separate from the UI so they can be unit tested.
- Keep the timeline model serializable and give each segment a source ID, so the later features below can be added.

## Build Phases

Build in this order, and **stop for the user's review after each phase**:

| Phase | Scope |
|---|---|
| 0 | Prototype: mpv playing inside egui, tested on Arch Linux |
| 1 | Cutter |
| 2 | Audio Extractor |
| 3 | Compressor |
| 4 | Packaging |

Write Windows code in every phase, not only at the end, and run the basic Windows checks in [BUILD.md](BUILD.md#building-for-another-platform). The full Windows check happens once, before release, when the user switches to their Windows partition. Until then, report Windows behavior as untested.

Planned for later, **do not build now**: project save/load, and several videos on the timeline.

## When to Use the Other Docs

| Read this | When you are |
|---|---|
| [BUILD.md](BUILD.md) | Setting up the environment, running the app, running checks or tests (including the required test cases), or making a build |
| [PACKAGING.md](PACKAGING.md) | Producing an installer or bundle, signing, or preparing a release or deployment |
| [TRACKER.md](TRACKER.md) | Almost never. Only to investigate a regression, understand why a past change was made, or answer a question about project history. Search it (for example with `grep -n "keyword" TRACKER.md`); do not read it top to bottom. |

## Project Links

| Resource | Link | Use it for |
|---|---|---|
| Repository | <https://github.com/Arik-Ahnaf/Vix> (public) | Source, issues, pull requests |
| Design | `Vix.figcraft`, kept on the user's computer and opened in FigCraft | Layouts, colours, type and components |

In the design file:

- Page "00 · Design System" has the guidelines, icons and components. Page "Editor" has the screens.
- Build the GUI from the frame "Video Editor 1 · Razor only" for now. Ignore the other two editor frames; they show Text, Adjust and Speed tools, which are out of scope.
- The Compressor and Audio Extractor have tabs in the top bar, but no screens yet. The user will design them later; do not invent layouts for them.
- Where the design and this file disagree on scope or behavior, this file wins. The guidelines' "Platform: web" line is a mistake: Vix is a native desktop app.

## Rules for These Documents

1. **Read only what the task needs.** Read BUILD.md or PACKAGING.md only when the task involves building or packaging.
2. **Do not read TRACKER.md routinely.** Open it only when history is truly necessary, and search for the relevant entries rather than reading the whole file. Tracker entries describe the past; check the current code before trusting them.
3. **Log every major implementation in TRACKER.md.** After completing a major feature, fix, refactor, or infrastructure change, append one entry to the end of TRACKER.md in the format described at its top. Get the timestamp from the system (`date '+%Y-%m-%d %H:%M %Z'`); never guess it. You can append without reading the file, for example with `cat >> TRACKER.md <<'EOF'`. Small edits, typo fixes, and work in progress do not get entries.
4. **Leave AGENTS.md, BUILD.md, and PACKAGING.md alone unless they are stale.** Edit them only when what they say is no longer true, such as a changed command, a new dependency, a new target, or a moved link. Fix the stale part only. Never add progress notes, achievements, or feature write-ups to them; that history belongs in TRACKER.md.
