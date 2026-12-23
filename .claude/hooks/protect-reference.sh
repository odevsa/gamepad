#!/usr/bin/env bash
# PreToolUse: reference/ is the read-only legacy app (CLAUDE.md rule 7).
input="$(cat)"
command -v jq >/dev/null 2>&1 || exit 0
path="$(printf '%s' "$input" | jq -r '.tool_input.file_path // .tool_input.notebook_path // empty')"
[ -z "$path" ] && exit 0
case "$path" in
  "$CLAUDE_PROJECT_DIR"/reference/*|reference/*)
    echo "Blocked: reference/ is the read-only legacy implementation. Port behaviour into the new crates instead (see docs/reference-analysis.md)." >&2
    exit 2 ;;
esac
exit 0
