#!/usr/bin/env bash
# Stop: if Rust sources or specs changed since the last successful check, run the
# fast quality gate (architecture + conventions + pure-crate tests). On failure the
# agent is asked to keep working and fix it. Full gate: `just verify`.
input="$(cat)"
if command -v jq >/dev/null 2>&1; then
  active="$(printf '%s' "$input" | jq -r '.stop_hook_active // false')"
  [ "$active" = "true" ] && exit 0
fi
cd "$CLAUDE_PROJECT_DIR" || exit 0
[ -f Cargo.toml ] || exit 0
marker="target/.claude-verified"
mkdir -p target
changed="$(find src crates data docs/specs -newer "$marker" \( -name '*.rs' -o -name '*.json' -o -name '*.md' -o -name 'Cargo.toml' \) 2>/dev/null | head -1)"
[ -f "$marker" ] && [ -z "$changed" ] && exit 0

out="$( { python3 scripts/check_architecture.py && python3 scripts/check_conventions.py && cargo test -q -p gamepad-core -p gamepad-i18n -p gamepad-theme 2>&1; } 2>&1 )"
status=$?
if [ $status -ne 0 ]; then
  reason="$(printf 'Quality gate failed (fix before finishing):\n%s' "$(printf '%s' "$out" | tail -40)")"
  jq -n --arg r "$reason" '{decision: "block", reason: $r}'
  exit 0
fi
touch "$marker"
exit 0
