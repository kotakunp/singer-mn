# Plan 003: Open a GPUI shell with Futureboard-inspired tokens

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving to the
> next step. If anything in the "STOP conditions" section occurs, stop and
> report — do not improvise. Do **not** update `plans/README.md`.
>
> **Drift check (run first)**: `git diff --stat HEAD -- crates/singer-app`
> Plan 001 must exist. `crates/singer-app/src/main.rs` currently prints a
> line and has no `gpui` dependency. If `gpui` is already in
> `crates/singer-app/Cargo.toml`, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: MED (first GPUI compile on Windows; slow; feature flags)
- **Depends on**: plans/001-create-workspace-and-verification-baseline.md
- **Category**: direction
- **Planned at**: after 001, 2026-08-19

## Why this matters

The product is a native desktop editor. Without a window there is nothing
to put a piano roll in. We take Futureboard Studio's *design contract*
(graphite surfaces, cyan as the only accent for selection/focus, compact
chrome, honest state) and GPUI 0.2.2 from crates.io — we do **not** vendor
Futureboard or enable Linux-only GPUI features on Windows.

## Current state

- Binary is a println placeholder.
- Target OS: Windows 10+.
- Use **crates.io `gpui` 0.2.2**. There is no `gpui_platform` crate on
  crates.io. Do not add `gpui_platform`.
- Futureboard's own native crate warns: do not enable `wayland`/`x11`
  globally or Windows builds pull Linux deps.

`crates/singer-app/Cargo.toml` dependencies must be:

```toml
[dependencies]
singer-score = { path = "../singer-score" }
gpui = { version = "0.2.2", default-features = false, features = ["font-kit", "windows-manifest"] }
```

If 002 already landed, `singer-score` has real types; do not use
`workspace_ok`.

## Commands you will need

```powershell
$env:Path = "C:\Users\kotak\.cargo\bin;" + $env:Path
Set-Location C:\Users\kotak\Desktop\singer-mn
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p singer-app
```

`cargo build -p singer-app` is expected to take several minutes the first
time. Do not treat slowness as failure.

Do **not** require `cargo run` to return (it opens a window). Build
success is the gate. Optionally run it yourself to screenshot; not
required for done.

## Scope

**In scope**:

- `crates/singer-app/Cargo.toml`
- `crates/singer-app/src/main.rs`
- `crates/singer-app/src/theme.rs`
- `crates/singer-app/src/workspace.rs`

**Out of scope**: piano roll drawing (004), JSON editing (005),
gpui-component, Futureboard source, Linux/macOS extra features, CEF.

## Git workflow

- Commit: `feat: open gpui workspace shell with theme tokens`
- Do not push.

## Suggested executor toolkit

- GPUI 0.2.2 hello-world pattern (crates.io). `Application::new().run`.
- Futureboard DESIGN.md ideas to honor, not copy:
  - graphite surfaces, cyan only for focus/selection/primary
  - no decorative glow/glass
  - compact labels
  - UI must not lie: if render is not wired, do not draw a fake Play that
    looks active. A disabled-looking status text is honest.

## Steps

### Step 1: Add gpui dependency

Edit `crates/singer-app/Cargo.toml` as above. Do not add gpui to the
workspace root unless you also want version pinning; pinning in the app
crate is enough.

**Verify**: `cargo metadata --format-version 1 --no-deps` is unnecessary.
Go to step 2; first compile happens there.

### Step 2: `theme.rs`

Use `gpui::rgb` / `gpui::Rgba`. Define a `Theme` struct with named fields
(not magic numbers at call sites):

- `bg_base` — workspace, approx `0x1B1D21`
- `bg_panel` — working panel, approx `0x22252B`
- `bg_raised` — raised chrome, approx `0x2A2E36`
- `border` — `0x3A3F49`
- `text` — `0xD6D8DE`
- `text_muted` — `0x8B909A`
- `accent` — cyan signal `0x3DC7C7` (selection/focus only)
- `note_fill` — `0x4A5568`
- `lyric_fill` — `0x2F3B48`

`impl Default for Theme`. Keep colors in one file.

### Step 3: `workspace.rs`

```rust
use gpui::{div, prelude::*, Context, IntoElement, Window, rgb};
use crate::theme::Theme;

pub struct Workspace {
    pub theme: Theme,
    pub status: String, // e.g. "No score loaded"
}

impl gpui::Render for Workspace {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // three horizontal bands, full window:
        // top: 36px chrome "singer-mn" + muted status
        // middle: flex-1 panel labeled "score" (empty for now)
        // bottom: 48px transport chrome with text "Render (not wired)"
        // using theme tokens. Do NOT put a colorful fake play button.
    }
}
```

Layout: `div().flex().flex_col().size_full().bg(theme.bg_base)` etc.
Use `px()` for the 36 / 48 chrome heights. Text color from tokens.
Title string: `singer-mn`.

Match GPUI 0.2.2 `Render` signature. If the crate's `Render` uses
`fn render(&mut self, cx: &mut ViewContext<Self>)` instead of
`(Window, Context)`, **adapt to the installed 0.2.2 signature**. That is
an allowed adaptation. Do not upgrade gpui past 0.2.2.

### Step 4: `main.rs`

Pattern for gpui 0.2.2:

```rust
mod theme;
mod workspace;

use gpui::{
    App, Application, Bounds, WindowBounds, WindowOptions, prelude::*, px, size,
};
use workspace::Workspace;
use theme::Theme;

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1280.), px(720.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| Workspace {
                    theme: Theme::default(),
                    status: "No score loaded".into(),
                })
            },
        )
        .ok();
        cx.activate(true);
    });
}
```

If `titlebar: None` does not compile, drop that field.
If `open_window` closure is `|cx|` with one arg, adapt.
If `Application` is not in prelude, import it as shown.

Window title: if `WindowOptions` has `window_title` / `title`, set
`singer-mn`.

### Step 5: Verify

```powershell
$env:Path = "C:\Users\kotak\.cargo\bin;" + $env:Path
cargo test --workspace
cargo build -p singer-app
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

Expected: build exit 0. First GPUI compile may exceed 5 minutes.

If Linux-only crates fail to compile on Windows, you enabled `wayland` or
`x11` or left default features on. Fix the feature flags; do not add
those features.

### Step 6: Commit

`feat: open gpui workspace shell with theme tokens`

## Test plan

No windowed tests. `cargo test --workspace` still passes singer-score
tests. The app crate may have zero tests.

## Done criteria

- [ ] `cargo build -p singer-app` exits 0
- [ ] `cargo test --workspace` exits 0
- [ ] fmt + clippy `-D warnings` exit 0
- [ ] `gpui` version is 0.2.2 with `default-features = false`
- [ ] Features do not include `wayland` or `x11`
- [ ] Shell has top chrome, middle panel, bottom status; no fake Play

## STOP conditions

- GPUI 0.2.2 cannot be downloaded.
- Feature-flagged Windows build still pulls wayland and fails after you
  set `default-features = false`. Report the error; do not vendor Zed.
- You need gpui-component to draw three `div`s. You do not.
- Plan 001 is missing.

## Maintenance notes

Plan 004 draws into the middle panel. Keep `Theme` as the only color
source. Do not scatter `rgb(0x...)` in the roll later — pass `&Theme`.
