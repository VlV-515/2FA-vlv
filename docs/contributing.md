# Contributing

- Read `AGENTS.md` and `.claude/rules/` for conventions.
- Keep logic in `crates/core` with tests; keep components thin.
- All user-facing text goes in `src/lib/texts.json` (English and Spanish).
- Optional behavior needs a switch in Settings.
- Commit small, focused steps: `feat:`, `fix:`, `docs:`, `chore:`, `build:`.
- Run the validation commands of `AGENTS.md` before committing.
- Never commit real secrets or backups (`data-example.json` is gitignored).
- Do not add analytics or cloud sync. The update check is the only network code.
