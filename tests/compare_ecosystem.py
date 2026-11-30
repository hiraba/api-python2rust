"""Compare 30 standalone Rust ports with pinned Python packages on loopback."""
import argparse
from datetime import date, datetime, time
from html.parser import HTMLParser
from importlib.metadata import version
import json
import math
import os
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
from uuid import UUID

from http_helpers import fetch, server


def web_cases():
    from django.utils.text import slugify
    from flask.config import Config
    from werkzeug.utils import secure_filename
    from requests.utils import parse_header_links
    from httpx import QueryParams
    from urllib3.util.retry import Retry, RequestHistory
    from starlette.routing import compile_path
    from jinja2.filters import do_batch
    from markupsafe import escape
    from sqlalchemy.engine import URL

    yield (
        "django-slug",
        "slugify",
        lambda d: slugify(d["text"], d.get("allow_unicode", False)),
        [
            {"text": s, "allow_unicode": flag}
            for flag in (False, True)
            for s in (
                "",
                "  Hi__there --  ",
                "Crème brûlée 東京",
                "Ｆｏｏ Straße",
                "γειά ΣΟΣ",
                "नमस्ते",
                "a\x1cb!",
            )
        ],
        [],
    )

    def config(d):
        result = Config(".", d.get("initial"))
        with patch.dict(os.environ, d["variables"], clear=True):
            result.from_prefixed_env(prefix=d.get("prefix", "FLASK"))
        return dict(result)

    yield (
        "flask-config",
        "from-prefixed-env",
        config,
        [
            {"variables": {}},
            {"variables": {"APP_X": "4", "FLASK_X": "no"}, "prefix": "APP"},
            {"variables": {"FLASK_DB__PORT": "5432", "FLASK_DEBUG": "true", "IGNORED": "a"}},
            {
                "variables": {"FLASK_X__NAME": "Bob", "FLASK_X__ITEMS": "[1,2]"},
                "initial": {"X": {"ok": True}},
            },
            {"variables": {"FLASK_X": "null", "FLASK_Y": "unquoted"}},
        ],
        [{"variables": {"FLASK_X": "1", "FLASK_X__Y": "2"}}],
    )
    yield (
        "werkzeug-filename",
        "secure-filename",
        lambda d: secure_filename(d["filename"]),
        [
            {"filename": s}
            for s in (
                "",
                "résumé final.pdf",
                "a/b  c",
                ".document_",
                "  ...  ",
                "ＦＯＯ_東京-12",
                "A&B.txt",
            )
        ],
        [],
    )
    yield (
        "requests-links",
        "parse-header-links",
        lambda d: parse_header_links(d["header"]),
        [
            {"header": s}
            for s in (
                "",
                "<next>",
                '<page2>; rel="next", <page1>; rel="prev"',
                "<a>; title='hello'; type=text/plain",
                "<u>; tag=x; tag=y",
                "<n>; incomplete; rel=next",
            )
        ],
        [],
    )
    yield (
        "httpx-query",
        "multi-items",
        lambda d: QueryParams(d["query"]).multi_items(),
        [
            {"query": s}
            for s in (
                "",
                "tag=a&x=1&tag=b",
                "name=A+B&name=%E7%8C%AB",
                "a&x=&=two",
                "a=%FF&&b=%XX",
                "a=1;b=2",
                "literal=%2B",
            )
        ],
        [],
    )

    def delay(d):
        history = tuple(
            RequestHistory("GET", "/", None, 302 if r else 503, "/next" if r else None)
            for r in d["redirects"]
        )
        return Retry(
            backoff_factor=d["backoff_factor"],
            backoff_max=d.get("backoff_max", 120),
            history=history,
        ).get_backoff_time()

    yield (
        "urllib3-backoff",
        "get-backoff-time",
        delay,
        [
            {"redirects": rows, "backoff_factor": 0.5, "backoff_max": cap}
            for rows in (
                [],
                [False],
                [False, False],
                [True, False, False, False],
                [False, True],
                [False] * 12,
            )
            for cap in (2, 120)
        ],
        [],
    )

    def route(d):
        regex, _, converters = compile_path(d["template"])
        match = regex.match(d["path"])
        if not match:
            return None
        out = {k: converters[k].convert(v) for k, v in match.groupdict().items()}
        return {k: str(v) if isinstance(v, UUID) else v for k, v in out.items()}

    yield (
        "starlette-routes",
        "match-path",
        route,
        [
            {"template": t, "path": p}
            for t, p in [
                ("/books/{id:int}", "/books/42"),
                ("/books/{id:int}", "/books/042"),
                ("/books/{id:int}", "/books/no"),
                ("/{x}/{amount:float}", "/東京/2.25"),
                ("/log/{rest:path}", "/log/a/b"),
                ("/{x:uuid}", "/12345678123412341234123456789abc"),
                ("/v1.0", "/v1x0"),
                ("/", "/"),
            ]
        ],
        [{"template": "/{x:unknown}", "path": "/a"}, {"template": "/{x}/{x}", "path": "/a/b"}],
    )
    # Invalid and duplicate converters fail while compiling the upstream route.
    yield (
        "jinja-batch",
        "batch",
        lambda d: list(do_batch(d["items"], d["width"], d.get("fill_with"))),
        [
            {"items": items, "width": n, "fill_with": fill}
            for items in ([], [1, 2, 3], [{"x": 1}, "a", None, False])
            for n, fill in ((1, None), (2, None), (2, False), (3, "–"))
        ],
        [],
    )
    yield (
        "markupsafe-escape",
        "escape",
        lambda d: str(escape(d["text"])),
        [
            {"text": s}
            for s in ("", "hello", "<&>", """<a title="A&B">'猫'</a>""", "&amp;", "two\nlines")
        ],
        [],
    )

    def sql(d):
        args = {k: v for k, v in d.items() if k != "hide_password"}
        return URL.create(**args).render_as_string(hide_password=d.get("hide_password", True))

    yield (
        "sqlalchemy-url",
        "render-as-string",
        sql,
        [
            {"drivername": "sqlite", "database": "/tmp/app.db"},
            {
                "drivername": "postgresql",
                "username": "demo",
                "host": "::1",
                "port": 5432,
                "database": "my db",
            },
            {"drivername": "db", "username": "a/b", "password": "example@value", "database": "猫"},
            {
                "drivername": "db",
                "username": "a+b",
                "password": "example@value",
                "hide_password": False,
            },
            {"drivername": "db", "query": {"Z": "~ +/", "a": ["red", "青"]}},
            {"drivername": "db", "database": "a/b?#"},
        ],
        [],
    )


def data_cases():
    from pydantic import ByteSize, TypeAdapter
    from jsonschema import Draft202012Validator
    from jsonpointer import resolve_pointer
    from jsonpatch import apply_patch
    import tomli
    from packaging.version import Version
    from fastapi.encoders import jsonable_encoder
    import pytest
    from click import IntRange
    from rich.filesize import decimal
    from babel.lists import format_list

    parse = TypeAdapter(ByteSize).validate_python
    yield (
        "pydantic-bytes",
        "parse-bytes",
        lambda d: int(parse(d["value"])),
        [
            {"value": v}
            for v in (
                0,
                7,
                "42",
                "1.5 MiB",
                ".5 KB",
                "4bit",
                "2.25KiBit",
                "10 m",
                "1",
                "15 B",
                "2 GB",
            )
        ],
        [{"value": "many"}, {"value": "1XB"}, {"value": -7}, {"value": "-42"}, {"value": "1ib"}],
    )

    def valid(d):
        Draft202012Validator.check_schema(d["schema"])
        return Draft202012Validator(d["schema"]).is_valid(d["instance"])

    schema = {
        "type": "object",
        "required": ["id"],
        "properties": {"id": {"type": "integer"}},
        "additionalProperties": False,
    }
    yield (
        "jsonschema-core",
        "is-valid",
        valid,
        [
            {"schema": s, "instance": v}
            for s, vs in [
                (schema, [{}, {"id": 1}, {"id": True}, {"id": 1.0}, {"id": 1, "x": 2}]),
                (
                    {
                        "type": "array",
                        "items": {"type": "string", "minLength": 1},
                        "minItems": 1,
                        "maxItems": 2,
                    },
                    [["猫"], [1], [], [""]],
                ),
                ({"type": "string", "maxLength": 2}, ["🐟a", "abc"]),
                ({"required": ["a"]}, [None, False, {}]),
                ({"type": "number"}, [3.1, True]),
            ]
            for v in vs
        ],
        [{"schema": {"required": ["a", "a"]}, "instance": {}}],
    )

    def pointer(d):
        return resolve_pointer(
            d["document"], d["pointer"], **({"default": d["default"]} if "default" in d else {})
        )

    yield (
        "jsonpointer-resolve",
        "resolve-pointer",
        pointer,
        [
            {"document": {"a/b": [42]}, "pointer": "/a~1b/0"},
            {"document": {"~": 7}, "pointer": "/~0"},
            {"document": {"": "empty"}, "pointer": "/"},
            {"document": [1, 2], "pointer": ""},
            {"document": [None], "pointer": "/2", "default": None},
            {"document": {}, "pointer": "/a", "default": 9},
        ],
        [{"document": {}, "pointer": "/missing"}, {"document": {}, "pointer": "plain"}],
    )

    def patch_doc(d):
        return apply_patch(d["document"], d["patch"])

    src = {"a": [1, 2], "b": {}}
    yield (
        "jsonpatch-apply",
        "apply-patch",
        patch_doc,
        [
            {"document": src, "patch": p}
            for p in [
                [],
                [{"op": "add", "path": "/a/-", "value": 3}],
                [{"op": "remove", "path": "/a/0"}],
                [{"op": "replace", "path": "/b", "value": "text"}],
                [{"op": "copy", "from": "/a", "path": "/b/list"}],
                [{"op": "move", "from": "/a/0", "path": "/b/x"}],
                [
                    {"op": "test", "path": "/a/1", "value": 2},
                    {"op": "add", "path": "/b/k", "value": True},
                ],
            ]
        ],
        [
            {"document": src, "patch": [{"op": "test", "path": "/a/0", "value": 99}]},
            {"document": src, "patch": [{"op": "remove", "path": "/missing"}]},
        ],
    )

    def iso(v):
        if isinstance(v, (datetime, date, time)):
            return v.isoformat().replace("+00:00", "Z")
        if isinstance(v, dict):
            return {k: iso(x) for k, x in v.items()}
        if isinstance(v, list):
            return [iso(x) for x in v]
        return v

    yield (
        "tomli-read",
        "loads",
        lambda d: iso(tomli.loads(d["text"])),
        [
            {"text": s}
            for s in (
                "",
                'name="猫"\nactive=true\n',
                "[app]\nports=[8000,8001]",
                "[[books]]\nid=1\n[[books]]\nid=2",
                "x=0x20\ny=1.25",
                "day=2024-02-29\nt=12:30:00\ninstant=2024-01-01T00:00:00Z",
            )
        ],
        [{"text": "a=1\na=2"}, {"text": "[unclosed"}],
    )
    yield (
        "packaging-versions",
        "sort-versions",
        lambda d: [str(v) for v in sorted(map(Version, d["versions"]))],
        [
            {"versions": v}
            for v in (
                [],
                ["2.0", "1.0rc1", "v1.0", "1.0.post1"],
                ["1.0+ABC.02", "1.0+abc.1", "0!1.0"],
                ["1.dev1", "1a1", "1b2", "1!0", "1.0.0", "1.0"],
                ["1.2-1", "1.2pre1"],
            )
        ],
        [{"versions": ["not a version"]}],
    )

    def encode(d):
        args = d.copy()
        obj = args.pop("object")
        for key in ("include", "exclude"):
            if key in args:
                args[key] = set(args[key])
        return jsonable_encoder(obj, **args)

    yield (
        "fastapi-encoder",
        "jsonable-encoder",
        encode,
        [
            {"object": obj, **opts}
            for obj in (
                {"a": None, "_sa_v": 2, "b": {"a": "A", "c": 3}},
                [{"a": 1, "b": None}, None],
            )
            for opts in (
                {},
                {"include": ["b"]},
                {"exclude": ["a"], "exclude_none": True},
                {"sqlalchemy_safe": False},
            )
        ],
        [],
    )
    yield (
        "pytest-approx",
        "approx",
        lambda d: d["actual"]
        == pytest.approx(d["expected"], **{k: v for k, v in d.items() if k in ("rel", "abs")}),
        [
            {"expected": e, "actual": a, **kw}
            for e, a, kw in [
                ([], [], {}),
                ([1, 2], [1.0000001, 2], {}),
                ([0], [1e-13], {}),
                ([1], [2], {}),
                ([10], [11], {"rel": 0.1}),
                ([10], [10.05], {"abs": 0.01}),
                ([1, 2], [1], {}),
                ([1], [1], {"rel": 0, "abs": 0}),
            ]
        ],
        [],
    )

    def int_range(d):
        args = d.copy()
        value = args.pop("value")
        return IntRange(**args).convert(value, None, None)

    yield (
        "click-int-range",
        "convert",
        int_range,
        [
            {"value": "  +42 "},
            {"value": 2, "min": 2},
            {"value": 12, "min": 0, "max": 10, "clamp": True},
            {"value": 0, "min": 0, "min_open": True, "clamp": True},
            {"value": 4, "max": 4, "max_open": True, "clamp": True},
        ],
        [{"value": "no"}, {"value": 2, "max": 1}],
    )
    yield (
        "rich-filesize",
        "decimal",
        lambda d: decimal(**d),
        [
            {"size": n, "precision": p, "separator": s}
            for n in (0, 1, 999, 1000, 1250000, 999999, 10 ** 16)
            for p, s in ((0, ""), (2, " "))
        ],
        [],
    )
    yield (
        "babel-lists",
        "format-list",
        lambda d: format_list(d["items"], locale=d["locale"]),
        [
            {"locale": loc, "items": items}
            for loc in ("en", "de", "fr", "ja")
            for items in ([], ["A"], ["A", "B"], ["tea", "coffee", "水"], ["a", "b", "c", "d"])
        ],
        [],
    )


def misc_cases():
    from dateutil.relativedelta import relativedelta
    from openpyxl.utils.cell import range_boundaries
    import textdistance
    from more_itertools import windowed
    from toolz import assoc_in
    import mistune
    from cachetools import LRUCache
    from tenacity import wait_exponential
    import pywt

    def shift(d):
        return (
            date.fromisoformat(d["date"])
            + relativedelta(**{k: v for k, v in d.items() if k != "date"})
        ).isoformat()

    yield (
        "dateutil-shift",
        "shift-date",
        shift,
        [
            {"date": dt, **opts}
            for dt, opts in [
                ("2024-01-31", {"months": 1}),
                ("2023-01-31", {"months": 1}),
                ("2024-02-29", {"years": 1}),
                ("2024-01-31", {"months": -13, "days": 3}),
                ("2020-03-01", {"days": -1}),
                ("0001-01-01", {}),
            ]
        ],
        [{"date": "2024-02-30"}, {"date": "9999-12-31", "days": 1}],
    )
    yield (
        "openpyxl-ranges",
        "range-boundaries",
        lambda d: range_boundaries(d["range"]),
        [{"range": s} for s in ("A1", "$B$2:D10", "AA:BC", "3:10", "$Z$25", "ZZZ1", "z9:B4")],
        [{"range": "A1:C"}, {"range": "AAAA1"}],
    )
    yield (
        "textdistance-edit",
        "distance",
        lambda d: getattr(textdistance, d["metric"])(d["a"], d["b"]),
        [
            {"metric": m, "a": a, "b": b}
            for m in ("hamming", "levenshtein")
            for a, b in (
                ("", ""),
                ("", "a"),
                ("kitten", "sitting"),
                ("猫a", "a猫"),
                ("e\u0301", "é"),
                ("ab", "ba"),
                ("same", "same"),
            )
        ],
        [],
    )

    def windows(d):
        return list(
            windowed(d["items"], d["n"], fillvalue=d.get("fillvalue"), step=d.get("step", 1))
        )

    yield (
        "more-itertools-window",
        "windowed",
        windows,
        [
            {"items": list(range(length)), "n": n, "step": s, "fillvalue": "x"}
            for length in (0, 1, 4, 6)
            for n, s in ((1, 1), (3, 1), (3, 2), (2, 4), (4, 3))
        ],
        [{"items": [1], "n": 0}, {"items": [], "n": 1, "step": 0}],
    )
    yield (
        "toolz-assoc",
        "assoc-in",
        lambda d: assoc_in(d["mapping"], d["keys"], d["value"]),
        [
            {"mapping": m, "keys": k, "value": v}
            for m, k, v in [
                ({}, ["a"], 1),
                ({}, ["a", "b"], None),
                ({"a": {"x": True}}, ["a", "b"], [1, 2]),
                ({"a": 1, "b": 2}, ["a"], {"x": 3}),
            ]
        ],
        [
            {"mapping": {}, "keys": [], "value": 1},
            {"mapping": {"a": 1}, "keys": ["a", "x"], "value": 2},
        ],
    )
    md = mistune.create_markdown(escape=True)
    yield (
        "mistune-blocks",
        "render",
        lambda d: md(d["text"]),
        [
            {"text": s}
            for s in (
                "",
                "# Note\n\nA **bold** word.",
                "*em* and `<a>`",
                "Title\n=====\n",
                "hello\nworld",
                'Hi "me" and A & B',
                "```py\na < b\n```",
                "## 東京\n\ntext\n\nmore",
            )
        ],
        [],
    )

    def cache(d):
        lru = LRUCache(d["maxsize"])
        reads = []
        for op in d["operations"]:
            if op["op"] == "get":
                reads.append(lru[op["key"]])
            elif op["op"] == "delete":
                del lru[op["key"]]
            else:
                lru[op["key"]] = op["value"]
        return {"reads": reads, "entries": dict(lru)}

    def put(k, v):
        return {"op": "put", "key": k, "value": v}

    def get(k):
        return {"op": "get", "key": k}

    yield (
        "cachetools-lru",
        "simulate",
        cache,
        [
            {"maxsize": 2, "operations": seq}
            for seq in (
                [],
                [put("a", 1), get("a")],
                [put("a", 1), put("b", 2), get("a"), put("c", 3)],
                [put("a", 1), put("b", 2), put("a", 9), put("c", 3)],
                [put("a", None), get("a"), {"op": "delete", "key": "a"}],
            )
        ],
        [{"maxsize": 1, "operations": [get("unknown")]}],
    )

    def schedule(d):
        strategy = wait_exponential(**{k: v for k, v in d.items() if k != "attempts"})
        return [strategy(SimpleNamespace(attempt_number=n)) for n in d["attempts"]]

    yield (
        "tenacity-wait",
        "wait-exponential",
        schedule,
        [
            {"attempts": a, **opts}
            for a in ([], [1, 2, 3, 4, 15, 1000])
            for opts in (
                {},
                {"multiplier": 0.5, "max": 3},
                {"exp_base": 1.5, "min": 2, "max": 50},
                {"multiplier": 0, "min": 1},
            )
        ],
        [],
    )

    def dwt(d):
        a, b = pywt.dwt(d["signal"], "haar", mode=d.get("mode", "symmetric"))
        return {"approximation": a.tolist(), "detail": b.tolist()}

    yield (
        "pywavelets-haar",
        "dwt",
        dwt,
        [
            {"signal": signal, "mode": mode}
            for signal in ([1.0], [-2, 3], [1, 2, 3, 4, 5], [0, -3, 5, -4, 7, 1])
            for mode in ("symmetric", "periodization", "periodic", "zero")
        ],
        [{"signal": []}],
    )


class HtmlEvents(HTMLParser):
    """Use decoded HTML text and tags to allow equivalent character references."""

    def __init__(self, body):
        super().__init__(convert_charrefs=True)
        self.events = []
        self.feed(body)
        self.close()

    def handle_starttag(self, tag, attrs):
        self.events.append(("start", tag, sorted(attrs)))

    def handle_endtag(self, tag):
        self.events.append(("end", tag))

    def handle_data(self, data):
        self.events.append(("text", data))


def equal(a, b):
    if isinstance(b, float):
        return isinstance(a, (int, float)) and math.isclose(a, b, rel_tol=1e-12, abs_tol=1e-14)
    if isinstance(b, (list, tuple)):
        return isinstance(a, list) and len(a) == len(b) and all(equal(x, y) for x, y in zip(a, b))
    if isinstance(b, dict):
        return isinstance(a, dict) and a.keys() == b.keys() and all(equal(a[k], b[k]) for k in b)
    return a == b


def compare(crate, route, reference, valid, invalid):
    with server(crate) as base:
        for case in valid:
            expected = reference(case)
            status, media, body = fetch(
                base + "/" + route, {"Content-Type": "application/json"}, json.dumps(case).encode()
            )
            assert status == 200 and media == "application/json", (crate, case, status, body[:240])
            actual = json.loads(body)
            match = (
                HtmlEvents(actual).events == HtmlEvents(expected).events
                if crate == "mistune-blocks"
                else equal(actual, expected)
            )
            assert match, (crate, case, actual, expected)
        for case in invalid:
            try:
                reference(case)
            except Exception:
                pass
            else:
                raise AssertionError((crate, "upstream accepted invalid case", case))
            status, _, body = fetch(
                base + "/" + route, {"Content-Type": "application/json"}, json.dumps(case).encode()
            )
            assert status == 422, (crate, case, status, body[:240])
    return len(valid) + len(invalid)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port")
    args = parser.parse_args()
    for line in Path(__file__).with_name("requirements-ecosystem.txt").read_text().splitlines():
        name, want = line.split("==")
        assert version(name) == want, (name, version(name), want)
    count = 0
    ports = 0
    for group in (web_cases, data_cases, misc_cases):
        for record in group():
            crate = record[0]
            if args.port and crate != args.port:
                continue
            n = compare(*record)
            print(f"{crate}: {n} cases passed", flush=True)
            count += n
            ports += 1
    if not ports:
        parser.error("unknown port")
    print(f"{count} cases passed across {ports} ports")


if __name__ == "__main__":
    main()
