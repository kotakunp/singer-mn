# Plan 001: Create Cargo workspace and verification baseline

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving to the
> next step. If anything in the "STOP conditions" section occurs, stop and
> report — do not improvise. Do **not** update `plans/README.md` (the
> reviewer maintains the index).
>
> **Drift check (run first)**: `git status --short`
> If `Cargo.toml`, `crates/`, `rust-toolchain.toml`, or `rustfmt.toml`
> already exist, STOP. This plan assumes an empty application tree (only
> `plans/` and git metadata may exist).

## Status

- **Priority**: P1
- **Effort**: S
- **Risk**: LOW
- **Depends on**: none
- **Category**: dx
- **Planned at**: empty tree, 2026-08-19

## Why this matters

The directory is empty. Nothing can be tested, formatted, or compiled.
Every later plan depends on a Cargo workspace, a rustfmt/clippy baseline,
and one command that proves the tree builds. Keep this plan free of GPUI
so verification stays fast (seconds, not the first GPUI compile).

## Current state

- Repo root: `C:\Users\kotak\Desktop\singer-mn`
- Present: `plans/` (advisor files only)
- Absent: `Cargo.toml`, `crates/`, `.gitignore`, `README.md`
- Rust: `C:\Users\kotak\.cargo\bin\rustc.exe` is `1.97.1`. It is **not**
  on the default PowerShell PATH. Prefix every cargo/rustc command with:

```powershell
$env:Path = "C:\Users\kotak\.cargo\bin;" + $env:Path
```

## Commands you will need

| Purpose | Command | Expected on success |
|---------|---------|---------------------|
| PATH | `$env:Path = "C:\Users\kotak\.cargo\bin;" + $env:Path` | `rustc --version` prints 1.97.x |
| Build | `cargo test --workspace` | exit 0, tests pass |
| Format | `cargo fmt --all --check` | exit 0 |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |

Working directory for all commands: `C:\Users\kotak\Desktop\singer-mn`.

## Scope

**In scope** (create these files only):

- `.gitignore`
- `rust-toolchain.toml`
- `rustfmt.toml`
- `Cargo.toml`
- `README.md`
- `AGENTS.md`
- `crates/singer-score/Cargo.toml`
- `crates/singer-score/src/lib.rs`
- `crates/singer-app/Cargo.toml`
- `crates/singer-app/src/main.rs`

**Out of scope**:

- Any `gpui` / `gpui_platform` dependency (plan 003)
- Score types / JSON (plan 002)
- UI (plans 003–005)
- `plans/` contents except you may leave them untouched
- Git remote, `git push`

## Git workflow

- Stay on `main`.
- One commit at the end: `feat: scaffold cargo workspace and verification baseline`
- Do not push. Do not add `origin`.

## Steps

### Step 1: Write `.gitignore`

Exact contents:

```gitignore
/target
**/*.rs.bk
.idea/
.vscode/
.DS_Store
Thumbs.db
*.pdb
```

**Verify**: file exists at repo root.

### Step 2: Write `rust-toolchain.toml`

```toml
[toolchain]
channel = "1.97.1"
components = ["rustfmt", "clippy"]
```

**Verify**: `rustc --version` still works after `rustup show` (channel may download once).

### Step 3: Write `rustfmt.toml`

```toml
edition = "2024"
max_width = 100
```

### Step 4: Write workspace `Cargo.toml`

```toml
[workspace]
resolver = "2"
members = ["crates/singer-score", "crates/singer-app"]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT"
publish = false

[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
dbg_macro = "deny"
```

### Step 5: Create `crates/singer-score`

`crates/singer-score/Cargo.toml`:

```toml
[package]
name = "singer-score"
version.workspace = true
edition.workspace = true
license.workspace = true
publish.workspace = true

[lints]
workspace = true

[dependencies]
```

`crates/singer-score/src/lib.rs`:

```rust
//! VocalRender / Khalkha score document. Types land in plan 002.

/// Workspace smoke test target. Remove when real types exist.
pub fn workspace_ok() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::workspace_ok;

    #[test]
    fn workspace_compiles() {
        assert!(workspace_ok());
    }
}
```

### Step 6: Create `crates/singer-app`

`crates/singer-app/Cargo.toml`:

```toml
[package]
name = "singer-app"
version.workspace = true
edition.workspace = true
license.workspace = true
publish.workspace = true

[lints]
workspace = true

[dependencies]
singer-score = { path = "../singer-score" }
```

`crates/singer-app/src/main.rs`:

```rust
fn main() {
    if singer_score::workspace_ok() {
        println!("singer-mn workspace ok");
    }
}
```

This binary is a placeholder. Plan 003 replaces `main.rs` with GPUI.

### Step 7: Write `README.md`

Keep it short:

```markdown
# singer-mn

Desktop score workbench for VocalRender (Mongolian / Khalkha first).
Synthesizer V–style note + lyric editor. Name is not final.

## Requirements

- Rust 1.97+ (`C:\Users\kotak\.cargo\bin` on this machine)
- Windows 10+ (MSVC toolchain)

## Commands

```powershell
$env:Path = "C:\Users\kotak\.cargo\bin;" + $env:Path
cargo test --workspace
cargo run -p singer-app
```

Scores are JSON. The editor document is `units[]` (see
`VocalRender-MN/examples/mn_score_input.json`). Flattened VocalRender
arrays are an export.

Inference stays in `VocalRender-MN`. This repo does not vendor the model.
```

### Step 8: Write `AGENTS.md`

```markdown
# Agent notes

- Workspace members: `singer-score` (no GPUI) and `singer-app` (UI).
- Do not put GPUI types in `singer-score`.
- Note durations are the 12 VocalRender tokens only.
- Prefix cargo with `C:\Users\kotak\.cargo\bin` on this Windows machine.
- `unsafe_code` is forbidden.
- Match rustfmt; do not fight clippy `-D warnings`.
```

### Step 9: Verify

```powershell
$env:Path = "C:\Users\kotak\.cargo\bin;" + $env:Path
Set-Location C:\Users\kotak\Desktop\singer-mn
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p singer-app
```

Expected: tests pass (1 test in singer-score), fmt/clippy exit 0, run prints
`singer-mn workspace ok`.

### Step 10: Commit

```powershell
git add .gitignore rust-toolchain.toml rustfmt.toml Cargo.toml README.md AGENTS.md crates
git status
git commit -m "feat: scaffold cargo workspace and verification baseline"
```

Do not `git add plans/` unless they are already tracked; do not delete plans.

## Test plan

- `workspace_compiles` in `crates/singer-score/src/lib.rs`.
- `cargo run -p singer-app` prints the ok line.

## Done criteria

- [ ] `cargo test --workspace` exits 0
- [ ] `cargo fmt --all --check` exits 0
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` exits 0
- [ ] `cargo run -p singer-app` prints `singer-mn workspace ok`
- [ ] No `gpui` in any `Cargo.toml`
- [ ] Only in-scope files added (plus `Cargo.lock` — creating the lockfile is required and allowed)

`Cargo.lock` is an extra allowed file. Do not add other crates.

## STOP conditions

- `crates/` or root `Cargo.toml` already exists with different members.
- `rustc` / `cargo` cannot be found even after prepending `C:\Users\kotak\.cargo\bin`.
- Clippy or test fails twice after a reasonable fix.
- You feel you need GPUI or score JSON to finish this plan.

## Maintenance notes

Plan 002 replaces `workspace_ok` with real score types. Plan 003 replaces
`singer-app` main with GPUI. Keep the workspace member list stable.
