#!/bin/sh
# Builds the demo site and puts it online: branch gh-pages of the remote "origin", served by GitHub Pages.
# The branch always holds a single commit, so that old compiled files do not pile up.
#
#   tools/publish_site.sh            build, check, show what would be sent
#   tools/publish_site.sh --push     and send it
set -e
cd "$(dirname "$0")/.."
if git grep -nF "$HOME" -- .; then
  echo "the files above contain a personal folder, nothing was sent" >&2
  exit 1
fi
python3 tools/build_site.py

index=$(mktemp -d)
trap 'rm -rf "$index"' EXIT
GIT_INDEX_FILE="$index/index"
export GIT_INDEX_FILE
git --work-tree=dist/site add -A -f .
tree=$(git write-tree)
commit=$(git commit-tree "$tree" -m "Demo site built from $(git rev-parse --short HEAD)")
git ls-tree -r -l "$commit"
if [ "$1" = "--push" ]; then
  # Only this generated branch is ever replaced.
  git push --force origin "$commit:refs/heads/gh-pages"
else
  echo "nothing was sent: use --push"
fi
