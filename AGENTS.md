# AGENTS.md: publish-kit

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->
Generated 2026-12-21 from engineering-standards/estate.yml.

**What this is**: estate release orchestration (publish order, rate limits, preflight).

| Registry | |
|---|---|
| area | dx |
| status | draft |
| crates.io | unpublished |
| docs tier | k |

**Canon**: validation ladder and invariants live in engineering-standards/
AGENTS.md; fleet rules in ~/.config/opencode/instructions/; key pattern
in the estate-keys skill. Dogfood before writing: `gh search code --owner WyattAu`.
<!-- gen-agents-md v1 managed: end -->

<!-- hand-authored: preserved on regeneration -->
## Hard rules

- Dry-run is the default. `--execute` is the only path that publishes.
- Never weaken a gate to make a release go out: the preflight is the gate.
- Registry checks that need network stay separate commands (incident-driven).
- Publishing holds a repo lease; release it when done.

## Known traps

- A crate is not installable until the index serves it: wait between dependent publishes.
- crates.io 429s name their reset instant; parse it, never retry blindly.
