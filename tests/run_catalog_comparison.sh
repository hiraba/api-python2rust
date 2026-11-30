#!/bin/sh
# Run from the repository root on Linux or macOS with Git, Cargo and Python 3.13.
set -eu
case "${1:-}" in
    beets) repo=beetbox/beets; rev=61ae14e0f7291df1588b300b2ac72072bb697950; crate=beets-library ;;
    thumbor) repo=thumbor/thumbor; rev=3c8f2c5515f126a397ec8987fd5c4a98421c96be; crate=thumbor-fit ;;
    healthchecks) repo=healthchecks/healthchecks; rev=9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac; crate=healthchecks-list ;;
    wger) repo=wger-project/wger; rev=6a8c5f7d67b50fe12f833b09dd67b47f527c65bf; crate=wger-catalog ;;
    anitya) repo=fedora-infra/anitya; rev=2852048f14ccd25164e80f612fc5a14e0d4dc930; crate=anitya-projects ;;
    *) echo "Usage: $0 {beets|thumbor|healthchecks|wger|anitya}" >&2; exit 2 ;;
esac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git init --quiet "$work/ref"
git -C "$work/ref" fetch --quiet --depth=1 "https://github.com/$repo.git" "$rev"
git -C "$work/ref" checkout --quiet --detach FETCH_HEAD
python3.13 -m venv "$work/venv"
py="$work/venv/bin/python"
case "$1" in
    beets) "$py" -m pip install -q "$work/ref[web]" ;;
    healthchecks) "$py" -m pip install -q -r "$work/ref/requirements.txt" ;;
    *) "$py" -m pip install -q "$work/ref" ;;
esac
cargo build --locked -p "$crate"
"$py" tests/compare_catalog.py "$1" --source "$work/ref"
