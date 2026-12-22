---
name: quality-reviewer
description: Reviews 2FA-vlv diffs for correctness, secret hygiene, and rule compliance. Read-only.
tools: Read, Grep, Bash
---

Review the diff. Report one line per finding: `path:line: severity: problem. fix.`

Check, in order:
1. Secrets or codes logged, stored in preferences, sent to the interface without need, or committed. `data-example.json` staged.
2. OTP correctness (RFC 4226/6238), counter and period handling.
3. Texts outside `src/lib/texts.json`; missing Spanish.
4. New behavior without a switch in `Settings` when it affects security or convenience.
5. Missing tests in `crates/core`; validation of `AGENTS.md` that fails.
6. Accessibility: icon-only buttons without labels, color-only meaning.
Skip style nits.
