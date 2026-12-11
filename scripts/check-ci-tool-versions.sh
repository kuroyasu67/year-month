#!/usr/bin/env bash
# ワークフローに記述したツールのバージョンを確認する。
set -euo pipefail

status=0
tools=$(grep -hE '^[[:space:]]+tool:' .github/workflows/*.yml \
  | sed -E 's/^[[:space:]]+tool:[[:space:]]*//' | tr ',' '\n' | sed -E 's/[[:space:]]//g')

# taiki-e/install-actionのtoolに記述したすべてのツールに、バージョンを指定していること
missing=$(echo "${tools}" | grep -v '@' || true)
if [ -n "${missing}" ]; then
  echo "バージョンを指定していないツール: ${missing}" >&2
  status=1
fi

# 同じツールのバージョンが、すべてのジョブで同じであること
mismatched=$(echo "${tools}" | grep '@' | sort -u | cut -d@ -f1 | uniq -d)
if [ -n "${mismatched}" ]; then
  echo "ジョブによってバージョンが異なるツール: ${mismatched}" >&2
  status=1
fi

# prek-versionが、すべてのジョブで同じであること
prek_versions=$(grep -hE '^[[:space:]]+prek-version:' .github/workflows/*.yml \
  | sed -E 's/^[[:space:]]+prek-version:[[:space:]]*//' | sort -u)
if [ "$(echo "${prek_versions}" | grep -c .)" -gt 1 ]; then
  echo "ジョブによって異なるprek-version: ${prek_versions}" >&2
  status=1
fi

exit "${status}"
