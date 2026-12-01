"""Compare independent Rust HTTP adapters and their documented examples with Python."""
import argparse
from importlib.metadata import version
import json
from pathlib import Path
import re

from http_helpers import equivalent, fetch, server


def check_port(crate, reference, fixtures, readme, invalid):
    contents = readme.read_text()
    sample = json.loads(re.search(r"-d '(.+)' ", contents)[1])
    documented = json.loads(re.search(r"```json\n(.+?)\n```", contents, re.S)[1])
    path = re.search(r"http://127\.0\.0\.1:\d+(/[^\s]+)", contents)[1]
    with server(crate) as base:
        for index, payload in enumerate([sample, *fixtures]):
            expected = reference(payload)
            status, kind, body = fetch(
                base + path,
                {"Content-Type": "application/json"},
                json.dumps(payload).encode(),
            )
            assert status == 200 and kind == "application/json", (
                crate,
                payload,
                status,
                body,
            )
            actual = json.loads(body)
            assert equivalent(actual, expected), (crate, payload, actual, expected)
            if index == 0:
                assert equivalent(documented, expected), (
                    crate,
                    "README example",
                    documented,
                    expected,
                )
        for payload in invalid:
            status, kind, body = fetch(
                base + path,
                {"Content-Type": "application/json"},
                json.dumps(payload).encode(),
            )
            assert (
                status == 422
                and kind == "application/json"
                and json.loads(body)["error"]
            ), (crate, payload, status, body)
    return len(fixtures) + 1, len(invalid)


def run_comparisons(cases, invalid_inputs, requirements, description, port_count):
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("--port", help="select one crate by name")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    for pin in (root / "tests" / requirements).read_text().splitlines():
        pkg, release = pin.split("==")
        if version(pkg) != release:
            raise RuntimeError(f"Install {pin} before comparing")
    readmes = {
        f.read_text().splitlines()[0]: f for f in (root / "ports").glob("*/*/README.md")
    }
    checked = boundaries = selected = 0
    failures = []
    for name, ref, fixtures in cases():
        if args.port and args.port != name:
            continue
        selected += 1
        try:
            comparisons, limits = check_port(
                name, ref, fixtures, readmes[f"# {name}"], invalid_inputs.get(name, [])
            )
        except (AssertionError, ValueError, RuntimeError) as exc:
            failures.append(f"{name}: {exc!r}")
            continue
        checked += comparisons
        boundaries += limits
        print(f"{name}: {comparisons} comparisons and {limits} boundary checks")
    if not selected:
        parser.error(f"Unknown port: {args.port}")
    if failures:
        raise AssertionError("\n".join(failures))
    assert args.port or selected == port_count, selected
    print(
        f"{selected} ports: {checked} comparisons and {boundaries} boundary checks passed"
    )
