"""Compare the 30 interoperability libraries with pinned Python releases over loopback."""
import argparse
from datetime import datetime, timedelta, timezone
from importlib.metadata import version
import json
from pathlib import Path
import re

from http_helpers import equivalent, fetch, server


def notebook_cases():
    from IPython.core.splitinput import split_user_input
    from ipywidgets import IntRangeSlider
    import nbformat
    from nbformat.v4.rwbase import split_lines
    from nbconvert.filters.ansi import strip_ansi
    from traitlets.config import Config
    from tqdm import tqdm
    from poetry.core.constraints.version import Version, parse_constraint

    yield "ipython-split-input", lambda d: split_user_input(d["line"]), [
        {"line": s}
        for s in (
            "",
            "  ",
            "  foo.bar(2)",
            "!! echo hello",
            "??%time",
            ";cmd arg",
            "%%bash",
            "x = 4",
            "/print 2",
            "!",
            "a*b?",
            ",x",
            "　?解析.平均 引数",
            "éclair.α(1)",
            "e\u0301cho",
            "a² = 1",
        )
    ]

    def slider(d):
        w = IntRangeSlider(min=d["min"], max=d["max"], value=(d["min"], d["max"]))
        try:
            w.value = tuple(d["value"])
            return list(w.value)
        finally:
            w.close()

    yield "ipywidgets-range", slider, [
        {"min": lo, "max": hi, "value": v}
        for lo, hi, v in (
            (0, 10, [0, 10]),
            (2, 2, [-5, 12]),
            (-10, 0, [-6, -3]),
            (0, 5, [9, 10]),
            (3, 6, [-4, -1]),
        )
    ]
    yield "nbformat-split-lines", lambda d: split_lines(
        nbformat.from_dict(d["notebook"])
    ), [
        {"notebook": {"cells": [{"cell_type": "markdown", "source": v}]}}
        for v in ("", "a\r\nb\nc\r", ["a\n", "b"], "a\x85b\u2028雪\u2029")
    ] + [
        {
            "notebook": {
                "metadata": {"x": 1},
                "cells": [
                    {
                        "cell_type": "code",
                        "source": "go",
                        "outputs": [
                            {"output_type": "stream", "text": "a\nb"},
                            {
                                "output_type": "display_data",
                                "data": {
                                    "image/png": "abc",
                                    "application/javascript": "x\ny",
                                    "image/svg+xml": "a\nb",
                                    "text/plain": ["z"],
                                },
                            },
                        ],
                    },
                    {
                        "cell_type": "markdown",
                        "attachments": {"file": {"text/plain": "a\nb"}},
                    },
                ],
            }
        }
    ]
    yield "nbconvert-strip-ansi", lambda d: strip_ansi(d["text"]), [
        {"text": s}
        for s in (
            "",
            "plain",
            "\x1b[1;32m緑\x1b[0m",
            "a\x1b[2Kb",
            "broken\x1b[12",
            "\x1b[4\nX",
            "\x1b]text",
            "\x1b[31m\x1b[1mA",
        )
    ]

    def config(d):
        value = Config(d["base"])
        value.merge(Config(d["overlay"]))
        return value

    yield "traitlets-config", config, [
        {"base": a, "overlay": b}
        for a, b in (
            ({}, {}),
            ({}, {"App": {"v": []}}),
            (
                {"App": {"Worker": {"x": 1}, "v": [1]}},
                {"App": {"Worker": {"y": 2}, "v": None}},
            ),
            ({"options": {"a": 1}}, {"options": {"b": 2}}),
            ({"_x": {"v": 0}}, {"_x": {"k": 1}}),
        )
    ]
    yield "tqdm-interval", lambda d: tqdm.format_interval(d["seconds"]), [
        {"seconds": t} for t in (0, -0.2, 59.99, 60, 3599, 3600, 86400, -7321.2)
    ]
    yield "poetry-caret", lambda d: parse_constraint(d["requirement"]).allows(
        Version.parse(d["version"])
    ), [
        {"requirement": r, "version": v}
        for r in ("^0", "^0.0", "^0.0.0", "^0.0.3", "^0.2", "^1", "^2.3.4")
        for v in ("0", "0.0.1", "0.0.4", "0.2.99", "0.3", "1.9", "2.3.4", "3.0")
    ]


def data_cases():
    import yaml
    import xmltodict
    from deepmerge import always_merger
    from copy import deepcopy
    from glom import glom, Path as GlomPath
    from django.conf import settings

    if not settings.configured:
        settings.configure()
    from rest_framework.throttling import SimpleRateThrottle
    from websockets.frames import Close
    from falcon.uri import parse_query_string
    from yarl import URL
    from bottle import parse_range_header

    yield "pyyaml-base-load", lambda d: list(
        yaml.load_all(d["yaml"], Loader=yaml.BaseLoader)
    ), [
        {"yaml": s}
        for s in (
            "",
            "# comment\n",
            "---\n",
            "a: 03\nb: false\nc:\n",
            "a: one\na: two\n",
            "[[{a: null}], []]",
            "text: |\n  one\n  two\n",
            "---\n1\n---\nx",
            'quoted: "a\\nb"\n',
        )
    ]
    yield "xmltodict-elements", lambda d: xmltodict.parse(d["xml"]), [
        {"xml": s}
        for s in (
            "<root/>",
            '<r id="a"/>',
            "<r><x>1</x><y/><x>2</x></r>",
            "<r> one <b>two</b> three </r>",
            "<a> x&amp;y </a>",
            "<r>text<!-- comment -->more</r>",
            "<r><![CDATA[<&>]]></r>",
        )
    ]
    yield "deepmerge-always", lambda d: always_merger.merge(
        deepcopy(d["base"]), d["overlay"]
    ), [
        {"base": a, "overlay": b}
        for a, b in (
            (1, True),
            ([1], [1, 2]),
            ({"a": 1}, {"a": {}}),
            ({}, []),
            ({"nested": {"x": []}}, {"nested": {"x": [None], "y": "new"}}),
            ("x", None),
        )
    ]
    yield "glom-path", lambda d: glom(d["data"], GlomPath(*d["path"])), [
        {"data": v, "path": p}
        for v, p in (
            ({}, []),
            ({"a.b": 1}, ["a.b"]),
            ({"": {"a": 2}}, ["", "a"]),
            ([1, 2, 3], [-3]),
            ({"x": [{"0": True}]}, ["x", 0, "0"]),
        )
    ]
    yield "drf-throttle-rate", lambda d: SimpleRateThrottle.parse_rate(
        None, d["rate"]
    ), [
        {"rate": r}
        for r in (
            None,
            "0/sec",
            "5/minute",
            "23/hour",
            "1/day",
            "-2/s",
            " 5 /h",
            "+04/days",
        )
    ]

    def close_frame(d):
        close = Close.parse(bytes(d["payload"]))
        return [int(close.code), close.reason]

    yield "websockets-close", close_frame, [
        {"payload": list(p)}
        for p in (
            b"",
            b"\x03\xe9",
            b"\x03\xf5busy",
            bytes([0x0B, 0xB8]) + "終了".encode(),
            bytes([0x13, 0x87]),
            b"\x03\xe8" + b"x" * 123,
        )
    ]
    yield "falcon-query", lambda d: parse_query_string(
        d["query"], keep_blank=d["keep_blank"], csv=d["csv"]
    ), [
        {"query": q, "keep_blank": b, "csv": c}
        for q in (
            "a=&b&=x&&",
            "x=a,,b&x=c%2Cd",
            "na+me=%E9%9B%AA&na%20me=+",
            "a=,,",
            "a=1&a=,,",
            "bad=%ff",
        )
        for b in (True, False)
        for c in (True, False)
    ]
    yield "yarl-path-suffix", lambda d: str(
        URL(d["url"], encoded=True).with_suffix(
            d["suffix"], keep_query=d["keep_query"], keep_fragment=d["keep_fragment"]
        )
    ), [
        {"url": url, "suffix": s, "keep_query": q, "keep_fragment": f}
        for url, s in (
            ("/a/.conf", ".bak"),
            ("/x.a.b", ""),
            ("/a.?x=1#top", ".v2"),
            ("/a%20b#frag", ".x"),
        )
        for q in (True, False)
        for f in (True, False)
    ]
    yield "bottle-byte-ranges", lambda d: list(
        parse_range_header(d["header"], d["length"])
    ), [
        {"header": h, "length": n}
        for h in (
            "",
            "other=1-2",
            "bytes=0-0,2-, -1",
            "bytes=-0,-100,4-2,10-99",
            "bytes=bad,1-x,2-9999999999999999999999999999999999999999999999",
        )
        for n in (0, 5, 21)
    ]


def date_cases():
    from icalendar import vDuration
    from croniter import croniter
    from workalendar.core import Calendar
    import pytz

    yield "icalendar-duration", lambda d: vDuration(
        timedelta(seconds=d["seconds"])
    ).to_ical().decode("ascii"), [
        {"seconds": s}
        for s in (
            0,
            1,
            59,
            60,
            3600,
            86400,
            604800,
            86401,
            -1,
            -60,
            -172801,
            86399999999999,
            -86399999913600,
        )
    ]
    yield "croniter-match", lambda d: croniter.match(
        d["schedule"], datetime.strptime(d["time"], "%Y-%m-%d %H:%M")
    ), [
        {"schedule": c, "time": t}
        for c in (
            "* * * * *",
            "0,30 9 * * 0,7",
            "*/15 */3 * * *",
            "30 9 1 6 1",
            "30 9 1 6 *",
            "5 1 * * 7",
        )
        for t in (
            "2024-06-01 09:30",
            "2024-06-02 09:30",
            "2024-06-03 09:30",
            "2024-07-01 09:30",
            "2024-06-02 01:05",
        )
    ]

    def nth(d):
        date = Calendar.get_nth_weekday_in_month(
            d["year"], d["month"], d["weekday"], d["n"]
        )
        return date.isoformat() if date else None

    yield "workalendar-weekday", nth, [
        {"year": y, "month": m, "weekday": w, "n": n}
        for y, m in ((2023, 2), (2024, 2), (2024, 12))
        for w in (0, 3, 6)
        for n in (1, 4, 5)
    ]
    yield "pytz-local-clock", lambda d: datetime.fromtimestamp(
        d["unix_seconds"], timezone.utc
    ).astimezone(pytz.timezone(d["zone"])).isoformat(), [
        {"unix_seconds": t, "zone": zone}
        for zone in (
            "UTC",
            "Asia/Tokyo",
            "America/New_York",
            "Europe/London",
            "Australia/Sydney",
        )
        for t in (946684800, 1710053999, 1710054000, 1730613599, 1730613600, 2145916799)
    ]


def document_cases():
    from reportlab.lib.units import toLength
    from pypdf import Transformation
    from docx import Document
    from fontTools.misc.bezierTools import calcCubicBounds
    from tifffile import transpose_axes
    import numpy as np
    from mido import tick2second
    from itertools import accumulate

    yield "reportlab-length", lambda d: toLength(d["length"]), [
        {"length": s}
        for s in ("0", "1in", "1i", "2cm", "-5mm", " 3pt", "2.5pica", "1e2")
    ]

    def transform(d):
        matrix = Transformation()
        for op in d["operations"]:
            if op["op"] == "rotate":
                matrix = matrix.rotate(op["degrees"])
            elif op["op"] == "translate":
                matrix = matrix.translate(op["x"], op["y"])
            else:
                matrix = matrix.scale(op["x"], op["y"])
        return [matrix.apply_on(p) for p in d["points"]]

    yield "pypdf-transform", transform, [
        {"points": [[0, 0], [0.5, -2]], "operations": ops}
        for ops in (
            [],
            [{"op": "rotate", "degrees": 90}],
            [
                {"op": "translate", "x": 2, "y": -3},
                {"op": "rotate", "degrees": -35},
                {"op": "scale", "x": -1, "y": 2},
            ],
        )
    ]

    def run_parts(d):
        run = Document().add_paragraph().add_run(d["text"])
        return [[node.tag.rsplit("}", 1)[-1], node.text or ""] for node in run._r]

    yield "docx-run-content", run_parts, [
        {"text": s}
        for s in ("", " plain ", "\t", "a\tb\r\nc", "x\r\r", "a<&>雪", "😀\n\t")
    ]
    yield "fonttools-curve-bounds", lambda d: calcCubicBounds(
        *(tuple(p) for p in d["points"])
    ), [
        {"points": p}
        for p in (
            [[0, 0]] * 4,
            [[0, 0], [1, 1], [2, 2], [3, 3]],
            [[0, 0], [10, -1], [-10, 4], [0, 0]],
            [[2, -2], [2, 3], [2, -3], [2, -2]],
            [[0, 3], [10, -10], [11, 3], [25, -2]],
        )
    ]

    def transpose(d):
        v = np.array(d["data"], dtype=np.int64).reshape(d["shape"])
        out = transpose_axes(v, d["axes"], asaxes=d["target"])
        return {"shape": list(out.shape), "data": out.ravel().tolist()}

    yield "tifffile-transpose", transpose, [
        {
            "shape": shape,
            "axes": axes,
            "target": target,
            "data": list(range(int(np.prod(shape)))),
        }
        for shape, axes, target in (
            ([2, 3], "YX", "XY"),
            ([2, 3], "YX", "CTZYX"),
            ([2, 0], "XY", "YX"),
            ([2, 3, 4], "CXY", "YXC"),
            ([], "", "Z"),
            ([2], "X", "X"),
        )
    ]
    yield "mido-tick-timing", lambda d: list(
        accumulate(tick2second(v, d["ticks_per_beat"], d["tempo"]) for v in d["deltas"])
    ), [
        {"deltas": d, "ticks_per_beat": q, "tempo": t}
        for d in ([], [0, 1, 479, 480, 0])
        for q, t in ((96, 400000), (480, 500000), (32, 1000000))
    ]


def structure_cases():
    import pyparsing as pp
    from tablib import Dataset
    from sortedcontainers import SortedList
    from anytree import Node, Walker

    grammar = pp.nested_expr(content=pp.Word(pp.alphanums + "._-"), ignore_expr=None)
    yield "pyparsing-nested", lambda d: grammar.parse_string(
        d["expression"], parse_all=True
    ).as_list()[0], [
        {"expression": s}
        for s in ("()", " ( a ) ", "(x(y)z)", "((() ()))", "(a-1\t .2\n_b)")
    ]

    def table(d):
        out = Dataset(*d["rows"], headers=d["headers"]).transpose()
        return None if out is None else {"headers": out.headers, "rows": list(out)}

    yield "tablib-transpose", table, [
        {"headers": h, "rows": r}
        for h, r in (
            (None, []),
            (["x"], []),
            (None, [[1], [2]]),
            (["id", "v"], [["a", 1], ["a", 2]]),
            (None, [[1, None], ["a", 3]]),
            (["k"], [["row1"]]),
        )
    ]
    yield "sortedcontainers-irange", lambda d: list(
        SortedList(d["values"]).irange(
            d["minimum"], d["maximum"], d["inclusive"], d["reverse"]
        )
    ), [
        {
            "values": [1, 3, 4, 3, 2, 1],
            "minimum": lo,
            "maximum": hi,
            "inclusive": [a, b],
            "reverse": rev,
        }
        for lo, hi in ((None, None), (1, 3), (3, 3), (4, 2))
        for a in (True, False)
        for b in (True, False)
        for rev in (True, False)
    ]

    def walk(d):
        nodes = {name: Node(name) for name in d["parents"]}
        for name, parent in d["parents"].items():
            if parent is not None:
                nodes[name].parent = nodes[parent]
        up, common, down = Walker().walk(nodes[d["start"]], nodes[d["end"]])
        return [[n.name for n in up], common.name, [n.name for n in down]]

    yield "anytree-walk", walk, [
        {"parents": {"a": None, "b": "a", "c": "a", "d": "b"}, "start": a, "end": b}
        for a in "abcd"
        for b in "abcd"
    ]


def cases():
    for group in (
        notebook_cases,
        data_cases,
        date_cases,
        document_cases,
        structure_cases,
    ):
        yield from group()


# Adapter limits are separate from the inputs compared directly with upstream.
BOUNDARIES = {
    "ipython-split-input": [{"line": "two\nlines"}],
    "ipywidgets-range": [{"min": 0, "max": 4, "value": [3, 1]}],
    "nbformat-split-lines": [
        {"notebook": {"cells": [{"cell_type": "code", "outputs": {}}]}}
    ],
    "traitlets-config": [{"base": {"App": 1}, "overlay": {}}],
    "tqdm-interval": [{"seconds": 2 ** 53}],
    "poetry-caret": [{"requirement": "^0.1", "version": "0.1rc1"}],
    "pyyaml-base-load": [
        {"yaml": "a: &item x\nb: *item"},
        {"yaml": "[unfinished"},
        {"yaml": "[" * 70 + "a" + "]" * 70},
    ],
    "xmltodict-elements": [
        {"xml": "<!DOCTYPE a [<!ENTITY b 'x'>]><a>&b;</a>"},
        {"xml": "<r xmlns='urn:r'/>"},
    ],
    "glom-path": [
        {"data": [1], "path": [-2]},
        {"data": {"a.b": 1}, "path": ["a", "b"]},
    ],
    "drf-throttle-rate": [{"rate": "5/week"}, {"rate": "h"}],
    "websockets-close": [
        {"payload": [1]},
        {"payload": [3, 237]},
        {"payload": [3, 232, 255]},
    ],
    "yarl-path-suffix": [
        {"url": "/a/", "suffix": ".x", "keep_query": False, "keep_fragment": False}
    ],
    "icalendar-duration": [{"seconds": 86400000000000}],
    "croniter-match": [
        {"schedule": "*/0 * * * *", "time": "2024-01-01 00:00"},
        {"schedule": "0 24 * * *", "time": "2024-01-01 00:00"},
    ],
    "workalendar-weekday": [{"year": 2024, "month": 13, "weekday": 0, "n": 1}],
    "pytz-local-clock": [
        {"unix_seconds": 0, "zone": "UTC"},
        {"unix_seconds": 1710054000, "zone": "Unknown"},
    ],
    "reportlab-length": [{"length": "20px"}, {"length": "NaN"}],
    "docx-run-content": [{"text": "x\x00y"}],
    "fonttools-curve-bounds": [{"points": [[1e9, 0], [0, 0], [1, 2], [3, 4]]}],
    "tifffile-transpose": [
        {"data": [1, 2], "shape": [2], "axes": "X", "target": "XX"},
        {"data": [], "shape": [1], "axes": "X", "target": "X"},
    ],
    "mido-tick-timing": [{"deltas": [], "ticks_per_beat": 0, "tempo": 500000}],
    "pyparsing-nested": [
        {"expression": "(a"},
        {"expression": "(a) (b)"},
        {"expression": "(" * 65 + ")" * 65},
    ],
    "tablib-transpose": [{"rows": [[1], [2, 3]], "headers": None}],
    "anytree-walk": [
        {"parents": {"a": None, "b": None}, "start": "a", "end": "b"},
        {"parents": {"a": "b", "b": "a"}, "start": "a", "end": "b"},
    ],
}


def check_port(crate, reference, fixtures, readme):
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
        for payload in BOUNDARIES.get(crate, []):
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
    return len(fixtures) + 1, len(BOUNDARIES.get(crate, []))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", help="select one crate by name")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    for pin in (root / "tests/requirements-interop.txt").read_text().splitlines():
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
            comparisons, limits = check_port(name, ref, fixtures, readmes[f"# {name}"])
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
    assert args.port or selected == 30, selected
    print(
        f"{selected} ports: {checked} comparisons and {boundaries} boundary checks passed"
    )


if __name__ == "__main__":
    main()
