#!/usr/bin/env bash
# Says what a pull request is to be checked against, for the workflows that start with it:
#
#   target        rust or typescript, from the first line of .github/ci-target that is not a
#                 comment (see the file for what each means)
#   rust_changed  true when the pull request changes what the Rust port is made of, which
#                 is what the Rust workflow was started by before there was a switch
#
# Written to $GITHUB_OUTPUT, and to the log. Run from the root of a checkout of the pull
# request, with BASE set to the branch it is for.
set -euo pipefail

target="$(grep -v '^[[:space:]]*#' .github/ci-target | grep -v '^[[:space:]]*$' | head -n 1 | tr -d '[:space:]')"
case "$target" in
  rust | typescript) ;;
  *)
    echo "::error file=.github/ci-target::The target is '$target', and has to be rust or typescript."
    exit 1
    ;;
esac

# What the pull request changes, as the merge of it with the branch it is for differs from
# that branch. Only fetched where it is asked: the Rust workflow does not wait on it when
# the target says it runs anyway.
rust_changed=false
if [ "$target" = "rust" ]; then
  rust_changed=true
elif [ -n "${BASE:-}" ]; then
  git fetch --no-tags --depth=1 origin "$BASE"
  if git diff --name-only FETCH_HEAD HEAD \
    | grep -Eq '^(rust/|specs/rust/|\.github/workflows/rust\.yml$|\.github/scripts/ci-target\.sh$)'; then
    rust_changed=true
  fi
fi

echo "target=$target"
echo "rust_changed=$rust_changed"
{
  echo "target=$target"
  echo "rust_changed=$rust_changed"
} >> "${GITHUB_OUTPUT:-/dev/null}"
