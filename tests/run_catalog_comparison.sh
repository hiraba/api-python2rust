#!/bin/sh
# Run from the repository root on Linux or macOS with Git, Cargo and the Python version for the selected port.
set -eu
python=python3.13
suite=tests/compare_catalog.py
case "${1:-}" in
    beets) repo=beetbox/beets; rev=61ae14e0f7291df1588b300b2ac72072bb697950; crate=beets-library ;;
    thumbor) repo=thumbor/thumbor; rev=3c8f2c5515f126a397ec8987fd5c4a98421c96be; crate=thumbor-fit ;;
    healthchecks) repo=healthchecks/healthchecks; rev=9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac; crate=healthchecks-list ;;
    wger) repo=wger-project/wger; rev=6a8c5f7d67b50fe12f833b09dd67b47f527c65bf; crate=wger-catalog ;;
    anitya) repo=fedora-infra/anitya; rev=2852048f14ccd25164e80f612fc5a14e0d4dc930; crate=anitya-projects ;;
    pypiserver) repo=pypiserver/pypiserver; rev=14d1e994dc4160ffb1cd36191a72dc5005cb9aef; crate=pypiserver-index; python=python3.11; suite=tests/compare_discovery.py ;;
    jupyter) repo=jupyter-server/jupyter_server; rev=ca88f7e002cb545bebec3c91ac1bb9bed955fe34; crate=jupyter-contents; python=python3.11; suite=tests/compare_discovery.py ;;
    radicale) repo=Kozea/Radicale; rev=c21fa452214211a487536d963cd659b86dd752a5; crate=radicale-events; python=python3.11; suite=tests/compare_discovery.py ;;
    mapproxy) repo=mapproxy/mapproxy; rev=f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57; crate=mapproxy-capabilities; python=python3.12; suite=tests/compare_discovery.py ;;
    *) echo "Usage: $0 {beets|thumbor|healthchecks|wger|anitya|pypiserver|jupyter|radicale|mapproxy}" >&2; exit 2 ;;
esac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git init --quiet "$work/ref"
git -C "$work/ref" fetch --quiet --depth=1 "https://github.com/$repo.git" "$rev"
git -C "$work/ref" checkout --quiet --detach FETCH_HEAD
"$python" -m venv "$work/venv"
py="$work/venv/bin/python"
case "$1" in
    beets) "$py" -m pip install -q "$work/ref[web]" ;;
    healthchecks) "$py" -m pip install -q -r "$work/ref/requirements.txt" ;;
    pypiserver) "$py" -m pip install -q "$work/ref" WebTest beautifulsoup4 ;;
    radicale) "$py" -m pip install -q "$work/ref[test]" ;;
    mapproxy) "$py" -m pip install -q "$work/ref" WebTest ;;
    *) "$py" -m pip install -q "$work/ref" ;;
esac
cargo build --locked -p "$crate"
"$py" "$suite" "$1" --source "$work/ref"
