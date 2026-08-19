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
