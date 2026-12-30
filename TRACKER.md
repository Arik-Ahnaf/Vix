# Tracker

> **Agents: do not read this file unless it is truly necessary.** It is a write-mostly history log. Open it only to investigate a regression, understand why a past change was made, or answer a question about project history, and then search for what you need (`grep -n "keyword" TRACKER.md`) instead of reading it top to bottom.
>
> **Writing:** after each major implementation (feature, significant fix, refactor, dependency or infrastructure change), append one entry at the **end** of this file. Take the timestamp from `date '+%Y-%m-%d %H:%M %Z'`. Never edit or reorder past entries.

<!-- Entry format. Keep the "Files" line short: main paths only. Omit "Limitations" when there are none.

## YYYY-MM-DD HH:MM TZ — Short title of what was implemented
- **What:** What changed and why, in one to three sentences.
- **Files:** Main files or modules touched.
- **Verified:** Checks actually run and their results, or "not verified".
- **Limitations:** Known gaps or follow-ups, if any.
-->

## 2026-12-30 15:57 UTC — Project documentation initialized
- **What:** Created AGENTS.md, BUILD.md, PACKAGING.md, and TRACKER.md for a new project.
- **Files:** AGENTS.md, BUILD.md, PACKAGING.md, TRACKER.md
- **Verified:** Documentation only; build and packaging commands not run.
- **Limitations:** Open decisions: Windows build machine, minimum Windows and ffmpeg versions, AppImage and installer tools, signing, distribution channel.

## 2026-12-30 22:20 +06 — Editor page UI
- **What:** Added the first code: an egui/eframe (glow) app that shows the editor page from the design frame "Video Editor 1 · Razor only", with sample data. Icons and the wordmark were exported from the design; Inter is bundled. Playing, scrubbing, zoom, mute and the go-to field work as UI only.
- **Files:** Cargo.toml, src/main.rs, src/editor/, src/widgets.rs, src/theme.rs, src/timecode.rs, assets/
- **Verified:** fmt, clippy and 6 unit tests pass; opened on Wayland and X11 (Arch, KDE); page driven headlessly at 960x640 and 1440x900; Windows type-check passes.
- **Limitations:** Import, Export, Undo, Redo, Full screen, the Razor cut and the clip handles do nothing yet. The sample video leaves out the design's caption, since titles are out of scope. Not run on Windows.
