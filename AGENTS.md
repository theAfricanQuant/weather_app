# Weather App — Agent Working Agreement

## Session start

1. Ask whether Ricky is editing in **`nvim`** (usual default) or **`zed`**, then stick to that editor's commands for the rest of the session.
2. Read [MISSION.md](MISSION.md) for project scope and [NOTES.md](NOTES.md) for learner preferences when planning a lesson.

## Copy-paste-ready commands

Every command handed to Ricky must run cleanly on first copy-paste from any working directory:

- Anchor paths to the absolute project root via a short variable so commands stay short and portable:
  ```bash
  W=/home/siseng/Documents/08_Personal/programing_languages/Rust/weather_app
  nvim "$W/src/models.rs"
  cargo run --manifest-path "$W/Cargo.toml"
  ```
- Keep every command line and code line **under 75 characters** so narrow terminal panes never wrap and split paths, identifiers, or format strings during copy-paste.
- Open directly to a target line when fixing a specific error (e.g. `nvim +42 "$W/src/weather_service.rs"`).

## Vim keystrokes (`nvim` and `zed` Vim mode)

Both `nvim` and `zed` run with Vim bindings enabled. Always give exact Normal-mode keystrokes whenever Ricky needs to delete, replace, join, or save text, and teach new motions naturally as they come up:

| Action | Keys |
|---|---|
| Save and exit | `Esc` → `:x` + Enter |
| Delete entire file | `Esc` → `ggdG` |
| Delete current line / N lines | `dd` / `5dd` |
| Delete to end of file | `dG` |
| Visual line delete | `V` → `j`/`k` → `d` |
| Join next line onto current | `J` |
| Paste from system clipboard (clean indent) | `"+p` *(Normal mode)* |
| Undo / Redo | `u` / `Ctrl+r` |

## Lesson and coding workflow

1. **Explain before code:** Introduce the lesson's goal in plain English first, pairing a short **Python parallel** with a **Nigerian metaphor** whenever it makes the Rust concept click.
2. **Grow one crate:** Each lesson extends the same binary crate in `src/` with plain `cargo run` (stdlib-only unless the lesson explicitly introduces a crate).
3. **Division of work:**
   - **Ricky** types/edits the Rust code in `src/` and runs `cargo run`.
   - **Agent** updates the matching lesson page in `lessons/00XX-*.html` (code-along + "What changed and why" + expected compiler warnings) so the published GitHub Pages site stays in sync.

## Git and Pull Request workflow

Every lesson and doc change ships through a Pull Request — `main` is updated only via merged PRs.

1. Confirm `cargo fmt` and `cargo run` succeed cleanly, leaving no unrelated formatting diffs in untouched files.
2. Sync `main` (`git checkout main && git pull --ff-only`), create a focused branch (e.g. `lesson-08-render-state` or `docs/...`), stage only the lesson's files, commit, and push.
3. Open the PR from the CLI with `gh pr create` (account `theAfricanQuant`) using a concise body with **Summary**, **Evidence**, and **Merge Danger**.
4. Hand Ricky the PR URL — **Ricky's job is to review and merge.**
