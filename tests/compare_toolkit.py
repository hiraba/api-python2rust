"""Exercise public HTTP endpoints against the Python releases in requirements-toolkit.txt."""
import argparse
import json
import math
import re
import zlib
from importlib.metadata import version
from pathlib import Path

from http_helpers import fetch, server

ROOT = Path(__file__).resolve().parents[1]


def cases():
    from aiohttp import encode_basic_auth
    from celery.utils.time import get_exponential_backoff_interval
    from kombu.compression import decompress
    from multidict import MultiDict
    from prometheus_client import Histogram
    from redis.crc import key_slot
    from tornado.escape import url_escape

    yield "celery-backoff", lambda d: get_exponential_backoff_interval(**d), [
        dict(factor=factor, retries=n, maximum=cap)
        for factor in (-2, 0, 3, 100)
        for n in (0, 5, 90)
        for cap in (-1, 1, 1000)
    ]
    yield "kombu-inflate", lambda d: list(decompress(bytes(d["body"]), "zlib")), [
        {"body": list(zlib.compress(data))}
        for data in (b"", b"abc", bytes(range(256)), b"x" * 20000)
    ] + [{"body": []}, {"body": [120, 156]}, {"body": [1, 2, 3]}]
    yield "redis-keyslot", lambda d: key_slot(d["key"].encode()), [
        {"key": s}
        for s in (
            "",
            "x",
            "{user}a",
            "b{user}",
            "{}{b}",
            "{open",
            "{a{b}c}",
            "地図",
            "a\x00b",
        )
    ]

    def histogram(d):
        metric = Histogram("latency", "Example", buckets=d["bounds"], registry=None)
        for number in d["observations"]:
            metric.observe(number)
        return [
            s.value for s in metric.collect()[0].samples if s.name.endswith("_bucket")
        ]

    yield "prometheus-histogram", histogram, [
        {"bounds": bounds, "observations": observations}
        for bounds in ([0], [-3, -1, 0, 9])
        for observations in ([], [-4, 0, 0, 9, 20], [-1])
    ]
    yield "tornado-url-escape", lambda d: url_escape(**d), [
        {"value": s, "plus": plus}
        for plus in (True, False)
        for s in ("", "a/b c", "~* +?=&%", "💡東京", "a\x00b")
    ]
    yield "aiohttp-basic-auth", lambda d: encode_basic_auth(**d), [
        {"login": "東京"},
        {"login": "a", "encoding": "utf-8"},
    ] + [
        {"login": s, "password": p, "encoding": e}
        for e in ("latin1", "utf8")
        for s, p in (
            ("", ""),
            ("user", "a:b"),
            ("bad:name", ""),
            ("ä", "été"),
            ("猫", "🔑"),
        )
    ]
    yield "multidict-values", lambda d: MultiDict(d["pairs"]).getall(d["key"], []), [
        {"pairs": pairs, "key": key}
        for key in ("", "a", "A", "猫")
        for pairs in ([], [["a", "1"], ["A", "2"], ["a", "3"], ["猫", "犬"]])
    ]

    from docutils.nodes import make_id
    from humanize import ordinal
    from inflection import underscore
    from markdown_it.common.utils import escapeHtml
    from pygments.lexers.diff import DiffLexer
    from tabulate import tabulate

    yield "humanize-ordinal", lambda d: ordinal(d["value"]), [
        {"value": n}
        for n in (-99, -21, -1, 0, 1, 2, 3, 9, 11, 12, 13, 21, 102, 111, 1003)
    ]
    yield "inflection-underscore", lambda d: underscore(d["word"]), [
        {"word": s}
        for s in (
            "",
            "FooBar",
            "HTTPServerID",
            "Version2XML",
            "Foo-BAR",
            "already_named",
            "東京API",
            "A٣B",
            "ΣΟΣ",
        )
    ]
    yield "tabulate-tsv", lambda d: tabulate(
        d["rows"], tablefmt="tsv", disable_numparse=True, stralign=None
    ), [
        {"rows": rows}
        for rows in (
            [],
            [[], []],
            [[""]],
            [["abc", "0"], ["  a ", ""]],
            [[" ", " b "], ["", "end"]],
        )
    ]

    def diff_tokens(d):
        patch = "".join(line + "\n" for line in d["lines"])
        return [
            [str(token), value]
            for _, token, value in DiffLexer().get_tokens_unprocessed(patch)
        ]

    yield "pygments-diff", diff_tokens, [
        {"lines": lines}
        for lines in (
            [],
            [""],
            [" ", " x", "!change", "---", "--- old", "+++ new"],
            ["< x", "> y", "Index: z", "diff --git", "=x"],
            ["@@ -1 +1 @@", "1,12c7", "12c7", "plain", "index", "12,4d1"],
            ["日本語", "１２"],
        )
    ]
    yield "markdown-it-escape", lambda d: escapeHtml(d["text"]), [
        {"text": s} for s in ("", "東京", "&amp;", "<x>", "Tom's", 'a & "b"')
    ]
    yield "docutils-id", lambda d: make_id(d["text"]), [
        {"text": s}
        for s in (
            "",
            "123",
            "12-4 A:B",
            "HTTP__API",
            "What's new?",
            " A\tB\nC ",
            "-9-x-1--",
        )
    ]

    import numpy as np
    import xarray as xr
    from dask.array.core import normalize_chunks
    from einops import rearrange
    from joblib.disk import memstr_to_bytes
    from seaborn import desaturate
    from skimage.exposure import rescale_intensity
    from statsmodels.tsa.tsatools import lagmat

    yield "xarray-diff", lambda d: xr.DataArray(d["values"], dims=["x"]).diff(
        "x", n=d["order"]
    ).values.tolist(), [
        {"values": values, "order": order}
        for values in ([], [3], [1.0, 2.0, -2.0, 0.5])
        for order in (0, 1, 2, 4)
    ]

    def patches(d):
        # An object matrix keeps each JSON value as one element.
        rows = d["matrix"]
        arr = np.empty((len(rows), len(rows[0])), dtype=object)
        for y, row in enumerate(rows):
            for x, value in enumerate(row):
                arr[y, x] = value
        return rearrange(
            arr, "(h p) (w q) -> (h w) (p q)", p=d["height"], q=d["width"]
        ).tolist()

    yield "einops-patches", patches, [
        {"matrix": [[1, "x", None, 3], [{"v": 4}, 5, [6], 7]], "height": h, "width": w}
        for h in (1, 2)
        for w in (1, 2, 3, 4)
    ]
    yield "seaborn-desaturate", lambda d: desaturate(d["rgb"], d["proportion"]), [
        {"rgb": rgb, "proportion": p}
        for rgb in ([1, 0, 0], [0.5, 0.5, 0.5], [0.1, 0.7, 0.95], [0, 0, 0])
        for p in (0.0, 0.3, 1.0, 1.5)
    ]
    yield "statsmodels-lagmat", lambda d: lagmat(
        d["values"], d["maxlag"], trim=d["trim"], original="in"
    ).tolist(), [
        {"values": [2, 3, 8, 1], "maxlag": lag, "trim": trim}
        for lag in (0, 1, 3, 4)
        for trim in ("none", "forward", "backward", "both")
    ]
    yield "dask-chunks", lambda d: normalize_chunks(
        tuple(d["chunks"]), shape=tuple(d["shape"])
    ), [
        {"shape": shape, "chunks": chunks}
        for shape, chunks in (
            ([], []),
            ([0], [1]),
            ([0], [-1]),
            ([4], [4]),
            ([5], [7]),
            ([1, 7, 6], [-1, 3, 2]),
        )
    ]
    yield "joblib-memory", lambda d: memstr_to_bytes(d["text"]), [
        {"text": s} for s in ("0K", "1.5M", "-.25K", "4G", "1e2K", "2m", "8", "xb", "")
    ]
    yield "skimage-intensity", lambda d: rescale_intensity(
        np.array(d["pixels"], dtype=float),
        in_range=tuple(d["in_range"]),
        out_range=tuple(d["out_range"]),
    ).tolist(), [
        {"pixels": [-4, 0, 0.5, 10], "in_range": bounds, "out_range": out}
        for bounds in ([0, 1], [-3, 2], [2, 2])
        for out in ([0, 255], [-1, 1], [4, 4])
    ]

    import arrow
    from bidict import bidict
    from boltons.iterutils import chunked
    from dotenv.variables import parse_variables
    from fsspec.utils import infer_compression
    from itsdangerous.encoding import base64_encode
    import jmespath
    from marshmallow.fields import Boolean
    from pyrsistent import pvector
    from xlsxwriter.utility import xl_rowcol_to_cell

    yield "bidict-inverse", lambda d: dict(bidict(d["mapping"]).inverse), [
        {"mapping": m}
        for m in ({}, {"cat": "猫"}, {"x": "y", "y": "x"}, {"a": "", "b": ""})
    ]
    yield "marshmallow-boolean", lambda d: Boolean().deserialize(d["value"]), [
        {"value": x}
        for x in (
            True,
            False,
            "Y",
            "FALSE",
            "yEs",
            "f",
            "1",
            0,
            1.0,
            2,
            "",
            None,
            [],
            {},
        )
    ]
    yield "fsspec-compression", lambda d: infer_compression(d["path"]), [
        {"path": s}
        for s in (
            "",
            ".gz",
            "..gz",
            "a.gz",
            "x/.log.gz",
            "bundle.TAR.XZ",
            "x.bz2",
            "x.LZMA",
            "x.Zip",
            "a.gz/b",
            "x.",
            "a.txt",
        )
    ]
    yield "jmespath-sort-by", lambda d: jmespath.search(
        "sort_by(@, &" + json.dumps(d["field"], ensure_ascii=False) + ")", d["items"]
    ), [
        {"items": items, "field": key}
        for items, key in (
            ([], "k"),
            ([{"a.b": "Z"}, {"a.b": "a"}], "a.b"),
            ([{"x": "b"}, {"x": "a", "n": 1}, {"x": "a", "n": 2}], "x"),
            ([{"x": "b"}, {}], "x"),
            ([{"x": "b"}, {"x": 1}], "x"),
        )
    ]
    yield "arrow-span", lambda d: [
        s.date().isoformat() for s in arrow.get(d["date"]).span(d["frame"])
    ], [
        {"date": day, "frame": frame}
        for day in ("2000-02-29", "2023-01-01", "2024-12-31", "2024-04-01")
        for frame in ("month", "quarter", "week", "year")
    ]
    yield "boltons-chunked", lambda d: chunked(d["items"], d["size"]), [
        {"items": items, "size": size}
        for items in ([], [1, "b", {"c": 3}, None, True])
        for size in (1, 2, 5, 8)
    ]

    def vector_updates(d):
        vector = pvector(d["values"])
        for index, value in d["updates"]:
            vector = vector.set(index, value)
        return list(vector)

    yield "pyrsistent-vector", vector_updates, [
        {"values": [1, 2], "updates": updates}
        for updates in ([], [[-1, 3]], [[2, "x"], [-3, 0]], [[3, 4]], [[-3, 0]])
    ]
    yield "dotenv-expand", lambda d: "".join(
        token.resolve(d["variables"]) for token in parse_variables(d["template"])
    ), [
        {
            "template": template,
            "variables": {"A": "", "B": None, "X": "hello", "nested": "${X}"},
        }
        for template in (
            "",
            "${A:-a}|${B:-b}|${C:-c}",
            "$X/${X}/${X}",
            "${nested}",
            "${broken",
            "${:-empty}",
            "${A:?bad}",
            "${A:-${X}}",
        )
    ]
    yield "xlsxwriter-cell", lambda d: xl_rowcol_to_cell(
        d["row"], d["column"], d["absolute_row"], d["absolute_column"]
    ), [
        {"row": row, "column": col, "absolute_row": ar, "absolute_column": ac}
        for row, col in ((0, 0), (14, 25), (99, 26), (0, 701), (1048575, 16383))
        for ar in (False, True)
        for ac in (False, True)
    ]
    yield "itsdangerous-base64", lambda d: base64_encode(bytes(d["data"])).decode(
        "ascii"
    ), [
        {"data": data}
        for data in ([], [0], [255], [251, 255], [1, 2, 3], list(range(256)))
    ]


# Requests outside the documented Rust subset have a separate assertion from
# parity cases: some (e.g. Unicode headings) are valid in the Python library.
LIMIT_CASES = {
    "kombu-inflate": [{"body": list(zlib.compress(b"x" * (2 ** 20 + 1)))}],
    "prometheus-histogram": [{"bounds": [1, 1], "observations": []}],
    "tabulate-tsv": [{"rows": [["a"], []]}, {"rows": [["a\tb"]]}],
    "pygments-diff": [{"lines": ["a\nb"]}],
    "docutils-id": [{"text": "日本語"}],
    "einops-patches": [{"matrix": [[1], [1, 2]], "height": 1, "width": 1}],
    "statsmodels-lagmat": [{"values": [0.0] * 1500, "maxlag": 1000, "trim": "none"}],
    "dask-chunks": [{"shape": [1000001], "chunks": [1]}],
    "joblib-memory": [{"text": "1e100G"}],
    "jmespath-sort-by": [{"items": [{"x": 1}, {"x": 2}], "field": "x"}],
    "arrow-span": [{"date": "9999-12-31", "frame": "year"}],
    "boltons-chunked": [{"items": [1], "size": 0}],
    "xlsxwriter-cell": [
        {"row": 1048576, "column": 0, "absolute_row": False, "absolute_column": False}
    ],
}


def equivalent(actual, expected):
    if isinstance(expected, bool):
        return actual is expected
    if isinstance(expected, (int, float)):
        return type(actual) in (int, float) and math.isclose(
            actual, expected, rel_tol=1e-12, abs_tol=1e-12
        )
    if isinstance(expected, (tuple, list)):
        return (
            isinstance(actual, list)
            and len(actual) == len(expected)
            and all(equivalent(a, b) for a, b in zip(actual, expected))
        )
    if isinstance(expected, dict):
        return (
            isinstance(actual, dict)
            and actual.keys() == expected.keys()
            and all(equivalent(actual[k], v) for k, v in expected.items())
        )
    return actual == expected


def main():
    from bidict import ValueDuplicationError
    from einops import EinopsError
    from jmespath.exceptions import JMESPathTypeError
    from marshmallow import ValidationError

    input_errors = {
        "kombu-inflate": (zlib.error,),
        "aiohttp-basic-auth": (ValueError,),
        "einops-patches": (EinopsError,),
        "seaborn-desaturate": (ValueError,),
        "statsmodels-lagmat": (ValueError,),
        "joblib-memory": (ValueError, IndexError),
        "bidict-inverse": (ValueDuplicationError,),
        "marshmallow-boolean": (ValidationError,),
        "jmespath-sort-by": (JMESPathTypeError,),
        "pyrsistent-vector": (IndexError,),
    }
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", help="select one Rust crate")
    args = parser.parse_args()
    pins = Path(__file__).with_name("requirements-toolkit.txt").read_text().splitlines()
    for pin in pins:
        name, release = pin.split("==")
        if version(name) != release:
            raise RuntimeError(f"Install {pin} before comparing")
    readmes = {
        f.read_text().splitlines()[0]: f for f in (ROOT / "ports").glob("*/*/README.md")
    }
    checked = 0
    boundaries = 0
    for crate, reference, inputs in cases():
        if args.port and args.port != crate:
            continue
        readme = readmes[f"# {crate}"]
        contents = readme.read_text()
        sample = json.loads(re.search(r"-d '(.+)' ", contents)[1])
        documented = json.loads(re.search(r"```json\n(.+?)\n```", contents, re.S)[1])
        path = re.search(r"http://127\.0\.0\.1:\d+(/[^\s]+)", contents)[1]
        with server(crate) as base:
            for idx, payload in enumerate([sample, *inputs]):
                try:
                    expected = reference(payload)
                except input_errors.get(crate, ()) as exc:
                    # Fixtures include invalid upstream inputs. An unexpected reference
                    # failure still surfaces if the Rust endpoint accepts that input.
                    if idx == 0:
                        raise
                    expected = exc
                status, _, body = fetch(
                    base + path,
                    {"Content-Type": "application/json"},
                    json.dumps(payload).encode(),
                )
                actual = json.loads(body)
                if isinstance(expected, Exception):
                    assert status == 422, (
                        crate,
                        payload,
                        repr(expected),
                        status,
                        actual,
                    )
                else:
                    assert status == 200 and equivalent(actual, expected), (
                        crate,
                        payload,
                        expected,
                        status,
                        actual,
                    )
                    if idx == 0:
                        assert equivalent(documented, expected), (
                            crate,
                            documented,
                            expected,
                        )
                checked += 1
            for payload in LIMIT_CASES.get(crate, []):
                status, _, body = fetch(
                    base + path,
                    {"Content-Type": "application/json"},
                    json.dumps(payload).encode(),
                )
                assert status == 422 and json.loads(body)["error"], (
                    crate,
                    status,
                    body,
                )
                boundaries += 1
        print(f"{crate}: {len(inputs) + 1} comparisons")
    if not checked:
        parser.error(f"unknown port: {args.port}")
    print(f"{checked} comparisons and {boundaries} port boundary checks passed")


if __name__ == "__main__":
    main()
