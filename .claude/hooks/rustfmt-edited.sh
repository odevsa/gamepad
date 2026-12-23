#!/usr/bin/env bash
# PostToolUse: keep edited Rust files formatted (docs/conventions/coding.md).
input="$(cat)"
command -v jq >/dev/null 2>&1 || exit 0
path="$(printf '%s' "$input" | jq -r '.tool_input.file_path // empty')"
case "$path" in
  *.rs)
    [ -f "$path" ] || exit 0
    case "$path" in "$CLAUDE_PROJECT_DIR"/reference/*) exit 0 ;; esac
    cd "$CLAUDE_PROJECT_DIR" && rustfmt --edition 2024 "$path" >/dev/null 2>&1 || true ;;
esac
exit 0
