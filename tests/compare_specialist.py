"""Compare 30 Rust library endpoints with their pinned Python reference releases."""
from datetime import date
from email.utils import parsedate_to_datetime, formatdate
import io
import json
from itertools import product
from types import SimpleNamespace
from unittest.mock import patch

from library_comparisons import run_comparisons


def plugin_order(p):
    import pluggy

    pm = pluggy.PluginManager("catalog")
    spec = pluggy.HookspecMarker("catalog")
    impl = pluggy.HookimplMarker("catalog")

    class Hooks:
        @spec
        def visit(self):
            """Return the plugin name."""

    pm.add_hookspecs(Hooks)

    def make_plugin(name, priority):
        class Plugin:
            @impl(tryfirst=priority == "tryfirst", trylast=priority == "trylast")
            def visit(self):
                return name

        return Plugin()

    for name, priority in p["plugins"]:
        pm.register(make_plugin(name, priority), name=name)
    return pm.hook.visit()


def omega_select(p):
    from omegaconf import OmegaConf

    value = OmegaConf.select(
        OmegaConf.create(p["config"]), p["path"], default=p["default"]
    )
    return OmegaConf.to_container(value) if OmegaConf.is_config(value) else value


def sql_names(p):
    import sqlparse

    identifier = sqlparse.parse("SELECT " + p["identifier"])[0].tokens[-1]
    return (
        identifier.get_real_name(),
        identifier.get_parent_name(),
        identifier.get_alias(),
    )


def peewee_rows(p):
    import peewee as pw

    db = pw.SqliteDatabase(":memory:")

    class Person(pw.Model):
        name = pw.TextField()
        age = pw.IntegerField()

        class Meta:
            database = db

    with db:
        db.create_tables([Person])
        if p["rows"]:
            Person.insert_many(p["rows"], fields=[Person.name, Person.age]).execute()
        return list(
            Person.select(Person.name, Person.age)
            .where(Person.age.in_(p["ages"]))
            .order_by(Person.name, Person.id)
            .tuples()
        )


def cache_expiry(p):
    from cachecontrol.heuristics import LastModified

    headers = {
        "date": formatdate(p["date"], usegmt=True),
        "last-modified": formatdate(p["modified"], usegmt=True),
    }
    if p["has_expires"]:
        headers["expires"] = headers["date"]
    if p.get("cache_control") is not None:
        headers["cache-control"] = p["cache_control"]
    with patch("cachecontrol.heuristics.time.time", return_value=p["now"]):
        result = LastModified().update_headers(
            SimpleNamespace(headers=headers, status=p["status"])
        )
    return int(parsedate_to_datetime(result["expires"]).timestamp()) if result else None


def period_dates(p):
    import pendulum

    day = pendulum.date(*map(int, p["date"].split("-")))
    return day.first_of(p["period"]).isoformat(), day.last_of(p["period"]).isoformat()


def working_date(p):
    from holidays import HolidayBase

    calendar = HolidayBase()
    calendar.update({date.fromisoformat(day): "holiday" for day in p["holidays"]})
    return calendar.get_nth_working_day(p["date"], p["offset"]).isoformat()


def heading_ids(p):
    from markdown.extensions.toc import slugify, unique

    seen = set()
    return [unique(slugify(title, "-"), seen) for title in p["headings"]]


def linear_uncertainty(p):
    from uncertainties import ufloat, nominal_value, std_dev

    variables = [ufloat(v, s) for v, s in p["variables"]]
    result = sum((weight * variables[i] for i, weight in p["terms"]), p["offset"])
    return nominal_value(result), std_dev(result)


def km_curve(p):
    from lifelines import KaplanMeierFitter

    durations, events = zip(*p["observations"])
    curve = KaplanMeierFitter().fit(durations, events).survival_function_.iloc[:, 0]
    return [(int(t), v) for t, v in curve.items()]


def rescale(p):
    import numpy as np
    from pydicom.dataset import Dataset
    from pydicom.pixels import apply_rescale

    ds = Dataset()
    ds.RescaleSlope = p["slope"]
    ds.RescaleIntercept = p["intercept"]
    return apply_rescale(np.asarray(p["pixels"], dtype=np.int32), ds).tolist()


def bezier_points(p):
    from svgpathtools import CubicBezier

    curve = CubicBezier(*(complex(x, y) for x, y in p["control"]))
    points = [curve.point(t) for t in p["parameters"]]
    return [(v.real, v.imag) for v in points]


def queue_times(p):
    import simpy

    env = simpy.Environment()
    resource = simpy.Resource(env, capacity=p["capacity"])
    result = [None] * len(p["jobs"])

    def job(index, arrival, duration):
        yield env.timeout(arrival)
        with resource.request() as request:
            yield request
            start = env.now
            yield env.timeout(duration)
            result[index] = (start, env.now)

    for index, (arrival, duration) in enumerate(p["jobs"]):
        env.process(job(index, arrival, duration))
    env.run()
    return result


def cases():
    from deepdiff import DeepDiff
    from pip._internal.models.search_scope import SearchScope
    from decouple import Csv
    import pathspec
    import jsonlines
    import ijson
    from hpack.hpack import encode_integer
    from hyperframe.frame import SettingsFrame
    import humanfriendly
    from num2words import num2words
    from fuzzywuzzy import fuzz
    from rank_bm25 import BM25Okapi
    import pretty_midi
    import colour
    import numpy as np
    from pint import UnitRegistry
    from zarr.core.chunk_key_encodings import (
        DefaultChunkKeyEncoding,
        V2ChunkKeyEncoding,
    )
    import trimesh

    units = UnitRegistry()
    yield "deepdiff-string-map", lambda p: DeepDiff(
        p["before"], p["after"], verbose_level=2
    ).to_dict(), [
        {"before": {}, "after": {}},
        {"before": {"x": "猫"}, "after": {"x": "猫"}},
        {"before": {"a": "1"}, "after": {}},
        {"before": {}, "after": {"a": "", "b": "2"}},
    ] + [
        {
            "before": {str(i): "old" for i in range(a)},
            "after": {str(i): "new" for i in range(offset, offset + b)},
        }
        for a, b, offset in product((0, 1, 3, 5), (0, 1, 3, 5), (0, 2))
    ]
    yield "pluggy-hook-order", plugin_order, [
        {"plugins": []},
        {
            "plugins": [
                ["p0", "normal"],
                ["p1", "trylast"],
                ["p2", "tryfirst"],
                ["p3", "trylast"],
                ["p4", "tryfirst"],
                ["p5", "normal"],
            ]
        },
    ]
    yield "pip-index-locations", lambda p: SearchScope(
        find_links=[], index_urls=p["indexes"], no_index=False
    ).get_index_urls_locations(p["project"]), [
        {
            "project": "A._-Z",
            "indexes": ["https://packages.example/simple/", "http://localhost:8000"],
        },
        {"project": "x", "indexes": []},
    ]
    yield "decouple-csv", lambda p: Csv(delimiter=p["delimiter"])(p["value"]), [
        {"value": None, "delimiter": ","},
        {"value": "a;;b;  ; c", "delimiter": ";"},
        {"value": "a\\|b|c#ignore", "delimiter": "|"},
        {"value": 'a,"",b', "delimiter": ","},
        {"value": "'x,y',z", "delimiter": ","},
    ]
    yield "pathspec-ignore", lambda p: [
        pathspec.PathSpec.from_lines("gitignore", p["patterns"]).match_file(path)
        for path in p["paths"]
    ], [
        {"patterns": ["?.py"], "paths": ["a.py", "ab.py", "lib/a.py/x"]},
        {"patterns": ["tmp/"], "paths": ["tmp", "a/tmp/b", "a/temp/b"]},
        {"patterns": [], "paths": ["x"]},
    ]
    yield "jsonlines-read", lambda p: list(
        jsonlines.Reader(io.StringIO(p["text"])).iter(
            allow_none=p["allow_null"], skip_invalid=p["skip_invalid"]
        )
    ), [
        {"text": "", "allow_null": False, "skip_invalid": False},
        {"text": "\ufeff1\r\nnull\nbad\n[]", "allow_null": True, "skip_invalid": True},
        {"text": "null\nfalse\n\n", "allow_null": False, "skip_invalid": True},
    ]
    yield "ijson-items", lambda p: list(
        ijson.items(
            io.BytesIO(json.dumps(p["document"]).encode()), p["prefix"], use_float=True
        )
    ), [
        {"document": None, "prefix": ""},
        {"document": [1, 2], "prefix": "item"},
        {"document": {"item": [{}, {"x": True}]}, "prefix": "item.item.x"},
        {"document": {"a": 3}, "prefix": "a.b"},
    ]
    yield "omegaconf-select", omega_select, [
        {"config": {"a": None}, "path": "a", "default": 7},
        {"config": [2, 4], "path": "-1", "default": 0},
        {"config": [2, 4], "path": "+1", "default": 0},
        {"config": [1, 2], "path": "-90", "default": "missing"},
        {"config": {}, "path": "missing.key", "default": "fallback"},
        {"config": {"x": 1}, "path": "", "default": None},
    ]
    yield "sqlparse-identifier", sql_names, [
        {"identifier": '"user"'},
        {"identifier": '"a.b" as "a"'},
        {"identifier": '"日本"."項目"'},
        {"identifier": '"a"."b"'},
    ]
    yield "peewee-membership", peewee_rows, [
        {"rows": [["a", 9], ["a", 4], ["A", 4], ["a", 9]], "ages": [4, 9, 9]},
        {"rows": [["q", 1]], "ages": []},
        {"rows": [], "ages": [1]},
    ]
    yield "cachecontrol-expiry", cache_expiry, [
        {"date": 100, "modified": 95, "now": 100, "status": 200, "has_expires": False},
        {
            "date": 1000000,
            "modified": 0,
            "now": 1000000,
            "status": 404,
            "has_expires": False,
            "cache_control": "public",
        },
        {"date": 100, "modified": 0, "now": 110, "status": 200, "has_expires": False},
        {"date": 100, "modified": 0, "now": 100, "status": 500, "has_expires": False},
        {"date": 100, "modified": 0, "now": 100, "status": 200, "has_expires": True},
    ]
    yield "hpack-integer", lambda p: list(encode_integer(p["value"], p["bits"])), [
        {"bits": bits, "value": n}
        for bits in range(1, 9)
        for n in [0, 2 ** bits - 2, 2 ** bits - 1, 2 ** bits, 99999]
    ]
    yield "hyperframe-settings", lambda p: list(
        SettingsFrame(
            stream_id=0, settings=dict(p["settings"]), flags=["ACK"] if p["ack"] else []
        ).serialize()
    ), [
        {"settings": [], "ack": True},
        {"settings": [], "ack": False},
        {"settings": [[255, 4294967295]], "ack": False},
    ]
    yield "pendulum-period", period_dates, [
        {"date": "1900-02-28", "period": "month"},
        {"date": "2000-02-15", "period": "month"},
        {"date": "2025-12-31", "period": "year"},
        {"date": "2020-10-01", "period": "quarter"},
    ]
    yield "holidays-working-day", working_date, [
        {"date": "2025-05-03", "offset": 0, "holidays": []},
        {"date": "2025-05-05", "offset": -1, "holidays": []},
        {"date": "2025-05-06", "offset": 0, "holidays": []},
    ]
    yield "humanfriendly-bytes", lambda p: humanfriendly.parse_size(
        p["size"], binary=p["binary"]
    ), [
        {"size": "12", "binary": True},
        {"size": "12", "binary": False},
        {"size": "0 B", "binary": True},
        {"size": "0 B", "binary": False},
        {"size": "1 kb", "binary": True},
        {"size": "1 kb", "binary": False},
        {"size": "2.5 GB", "binary": True},
        {"size": "2.5 GB", "binary": False},
        {"size": "1 TiB", "binary": True},
        {"size": "1 TiB", "binary": False},
    ]
    yield "num2words-english", lambda p: num2words(p["number"], lang="en"), [
        {"number": -999999999},
        {"number": -42},
        {"number": 0},
        {"number": 9},
        {"number": 10},
        {"number": 11},
        {"number": 19},
        {"number": 20},
        {"number": 21},
        {"number": 100},
        {"number": 110},
        {"number": 1001},
        {"number": 1010},
        {"number": 1100},
        {"number": 1000000},
        {"number": 1000001},
        {"number": 1023001},
    ] + [
        {"number": a + b}
        for a, b in product(
            (1000, 100000, 1000000, 123000000), (0, 1, 19, 21, 99, 100, 101, 999)
        )
    ]
    yield "markdown-heading-ids", heading_ids, [
        {"headings": ["", "!!!", "東京"]},
        {"headings": ["one", "one_1", "one", "one", "one_4", "one_4"]},
        {"headings": ["- dash -", "＿", "é", "E", "1.2"]},
    ] + [
        {
            "headings": [
                "",
                "_1",
                "",
                "x_0",
                "x",
                "x",
                "x_0",
                "x_0001",
                "x_0001",
                "x_9",
                "x_9",
            ]
        },
        {"headings": ["x_" + "9" * 24] * 3},
    ]
    yield "fuzzywuzzy-ratio", lambda p: fuzz.ratio(p["left"], p["right"]), [
        {"left": "", "right": ""},
        {"left": "", "right": "x"},
        {"left": "tide", "right": "diet"},
        {"left": "diet", "right": "tide"},
        {"left": "東京都", "right": "京都"},
        {"left": "ababba", "right": "baba"},
    ] + [
        {"left": a, "right": b}
        for a, b in product(("", "a", "ba", "baba", "aba", "aabba", "あaあ"), repeat=2)
    ]
    yield "bm25-okapi", lambda p: BM25Okapi(p["corpus"]).get_scores(
        p["query"]
    ).tolist(), [
        {"corpus": [["x", "x"], [], ["x", "y"]], "query": ["x", "x", "z"]},
        {"corpus": [["x"]], "query": []},
        {"corpus": [["a"], ["b"]], "query": ["b"]},
    ]
    yield "pretty-midi-pitch", lambda p: (
        pretty_midi.note_number_to_name(p["note"]),
        pretty_midi.note_number_to_hz(p["note"]),
    ), [{"note": n} for n in range(128)]
    yield "colour-srgb-linear", lambda p: colour.models.eotf_sRGB(
        np.asarray(p["channels"], dtype=float)
    ).tolist(), [
        {"channels": [0.01, 0.04044, 0.04045, 0.04046, 0.5]},
        {"channels": [0.003, 0.9]},
    ] + [
        {"channels": [0.0404499359, 0.040449936, 0.0404499361]}
    ]
    yield "pint-temperature", lambda p: float(
        units.Quantity(p["value"], p["source"]).to(p["target"]).magnitude
    ), [
        {"source": a, "target": b, "value": t}
        for a in ("K", "degC", "degF")
        for b in ("K", "degC", "degF")
        for t in (-40, 0, 100)
    ]
    yield "uncertainties-linear", linear_uncertainty, [
        {"variables": [[10, 2]], "terms": [[0, 1], [0, -1]], "offset": 5},
        {"variables": [], "terms": [], "offset": 7},
        {"variables": [[1, 0.5]], "terms": [[0, -2]], "offset": 4},
    ]
    yield "lifelines-km", km_curve, [
        {"observations": [[0, True]]},
        {"observations": [[3, False], [2, False]]},
        {"observations": [[3, True], [3, True], [1, True], [0, False], [8, False]]},
    ]
    yield "pydicom-rescale", rescale, [
        {"pixels": [], "slope": 0, "intercept": 0},
        {"pixels": [-3, 2], "slope": 0.25, "intercept": -10.5},
        {"pixels": [0, 1, 2], "slope": -1, "intercept": 0},
    ]
    yield "zarr-chunk-keys", lambda p: (
        DefaultChunkKeyEncoding if p["encoding"] == "default" else V2ChunkKeyEncoding
    )(separator=p["separator"]).encode_chunk_key(tuple(p["coords"])), [
        {"encoding": "default", "separator": "/", "coords": []},
        {"encoding": "default", "separator": "/", "coords": [0]},
        {"encoding": "default", "separator": "/", "coords": [0, 12, 3]},
        {"encoding": "default", "separator": ".", "coords": []},
        {"encoding": "default", "separator": ".", "coords": [0]},
        {"encoding": "default", "separator": ".", "coords": [0, 12, 3]},
        {"encoding": "v2", "separator": "/", "coords": []},
        {"encoding": "v2", "separator": "/", "coords": [0]},
        {"encoding": "v2", "separator": "/", "coords": [0, 12, 3]},
        {"encoding": "v2", "separator": ".", "coords": []},
        {"encoding": "v2", "separator": ".", "coords": [0]},
        {"encoding": "v2", "separator": ".", "coords": [0, 12, 3]},
    ]
    yield "trimesh-triangle-area", lambda p: trimesh.triangles.area(
        np.asarray(p["triangles"], dtype=float).reshape(-1, 3, 3)
    ).tolist(), [
        {"triangles": []},
        {
            "triangles": [
                [[0, 0, 0], [1, 1, 1], [2, 2, 2]],
                [[1, 2, 3], [-1, 0, 2], [5, 6, 2]],
            ]
        },
    ]
    yield "svgpathtools-cubic", bezier_points, [
        {"control": [[0, 0], [1, 0], [2, 0], [3, 0]], "parameters": [1, 0, 0.1, 0.75]},
        {"control": [[2, 2], [2, 2], [2, 2], [2, 2]], "parameters": []},
    ]
    yield "simpy-resource", queue_times, [
        {"capacity": 1, "jobs": []},
        {"capacity": 1, "jobs": [[1, 0], [1, 3], [1, 0], [8, 2]]},
        {"capacity": 3, "jobs": [[1, 1], [2, 1], [2, 2], [2, 3], [2, 4]]},
    ] + [
        {
            "capacity": capacity,
            "jobs": [[t // 3, (t * duration) % 5] for t in range(18)],
        }
        for capacity, duration in product((1, 2, 4), (0, 1, 3))
    ]


BOUNDARIES = {
    "deepdiff-string-map": [{"before": {"bad'key": "x"}, "after": {}}],
    "pluggy-hook-order": [{"plugins": [["a", "late"]]}],
    "pip-index-locations": [{"project": "../etc", "indexes": []}],
    "decouple-csv": [{"value": '"x', "delimiter": ","}],
    "pathspec-ignore": [{"patterns": ["**/*.py"], "paths": []}],
    "jsonlines-read": [
        {"text": "\n", "allow_null": True, "skip_invalid": False},
        {"text": "null", "allow_null": False, "skip_invalid": False},
    ],
    "ijson-items": [{"document": [], "prefix": ".a"}],
    "omegaconf-select": [
        {"config": 1, "path": "a", "default": None},
        {"config": [0], "path": "oops", "default": None},
        {"config": {"b": "${a}", "a": 1}, "path": "b", "default": None},
    ],
    "sqlparse-identifier": [{"identifier": "select *"}],
    "cachecontrol-expiry": [
        {"date": -1, "modified": 0, "now": 0, "status": 200, "has_expires": False}
    ],
    "hpack-integer": [{"value": 1, "bits": 0}, {"value": 2, "bits": 9}],
    "hyperframe-settings": [
        {"settings": [[1, 0]], "ack": True},
        {"settings": [[1, 0], [1, 2]], "ack": False},
    ],
    "pendulum-period": [{"date": "2025-02-29", "period": "month"}],
    "holidays-working-day": [{"date": "2025-01-01", "offset": 4000, "holidays": []}],
    "humanfriendly-bytes": [{"size": "-2KB", "binary": False}],
    "num2words-english": [{"number": 1000000000}],
    "fuzzywuzzy-ratio": [
        {
            "left": "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
            "right": "x",
        }
    ],
    "bm25-okapi": [{"corpus": [[]], "query": []}],
    "pretty-midi-pitch": [{"note": 128}],
    "colour-srgb-linear": [{"channels": [1.1]}],
    "pint-temperature": [{"value": 0, "source": "C", "target": "K"}],
    "uncertainties-linear": [
        {"variables": [[1, -1]], "terms": [], "offset": 0},
        {"variables": [], "terms": [[0, 1]], "offset": 0},
    ],
    "lifelines-km": [{"observations": []}],
    "pydicom-rescale": [{"pixels": [999], "slope": 1e308, "intercept": 0}],
    "zarr-chunk-keys": [{"encoding": "x", "separator": "/", "coords": []}],
    "svgpathtools-cubic": [
        {"control": [[0, 0], [1, 1], [2, 2], [3, 3]], "parameters": [2]}
    ],
    "simpy-resource": [
        {"capacity": 0, "jobs": []},
        {"capacity": 2, "jobs": [[4, 1], [1, 1]]},
    ],
}

if __name__ == "__main__":
    run_comparisons(cases, BOUNDARIES, "requirements-specialist.txt", __doc__, 30)
