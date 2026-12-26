#!/bin/sh

# SPDX-FileCopyrightText: 2026 Pei-Chen Lee
#
# SPDX-License-Identifier: MIT OR Apache-2.0

# Merge commits are exempt. Fail unless every other commit in BASE..HEAD carries its author's
# Developer Certificate of Origin sign-off (git commit -s).
# Usage: check-dco.sh BASE HEAD
set -eu

commits=$(git rev-list --no-merges "$1..$2")
status=0
for commit in $commits; do
  email=$(git log -1 --format=%ae "$commit")
  # Dependabot signs off with a different address from the one it commits with.
  if [ "$email" = '49699333+dependabot[bot]@users.noreply.github.com' ]; then
    email=support@github.com
  fi
  if ! git log -1 --format='%(trailers:key=Signed-off-by,valueonly)' "$commit" |
    sed -n 's/^[^<>]*<\([^<>]*\)>$/\1/p' |
    grep -qixF -- "$email"; then
    echo "::error::commit $commit has no Signed-off-by for its author; see CONTRIBUTING.md"
    status=1
  fi
done
exit $status
