"""Compare applied library ports via their public HTTP endpoints and pinned Python APIs."""
import argparse
from array import array
from importlib.metadata import version
import json
from pathlib import Path
import random
import re
import sys

from http_helpers import equivalent, fetch, server


def model_cases():
    from transformers.models.gpt2.tokenization_gpt2 import bytes_to_unicode
    from huggingface_hub import split_state_dict_into_shards_factory
    from datasets import Dataset
    from imblearn.metrics import geometric_mean_score
    import optuna
    import spacy
    from spacy.tokens import Doc
    from spacy.util import filter_spans
    from gensim.matutils import cossim
    import librosa

    yield "transformers-byte-alphabet", lambda d: "".join(
        bytes_to_unicode()[b] for b in d["data"]
    ), [
        {"data": v}
        for v in ([], list(range(256)), [160, 161, 172, 173, 174], list("東京".encode()))
    ]

    def shard_files(d):
        shards = split_state_dict_into_shards_factory(
            dict(d["tensors"]),
            get_storage_size=int,
            filename_pattern="weights{suffix}.bin",
            max_shard_size=d["limit"],
        )
        return list(shards.filename_to_tensors.values())

    yield "hf-weight-shards", shard_files, [
        {"tensors": [[str(i), n] for i, n in enumerate(sizes)], "limit": limit}
        for sizes in ([0], [2, 3, 1, 8, 2], [6, 10, 10, 4, 1], [10, 10], [])
        for limit in (5, 10)
    ]

    def shard_rows(d):
        # Dataset rows may be heterogeneous JSON; index a typed Arrow column, then select the supplied values.
        ids = Dataset.from_dict({"index": list(range(len(d["rows"])))})
        return [
            d["rows"][i]
            for i in ids.shard(d["count"], d["index"], contiguous=d["contiguous"])[
                "index"
            ]
        ]

    yield "datasets-shard", shard_rows, [
        {
            "rows": [0, "x", None, True, [2], {"k": 2}, 19],
            "count": n,
            "index": i,
            "contiguous": c,
        }
        for n in (1, 3, 7)
        for i in range(n)
        for c in (True, False)
    ]
    yield "imblearn-gmean", lambda d: float(
        geometric_mean_score(d["truth"], d["prediction"], average="binary")
    ), [
        {"truth": a, "prediction": b}
        for a, b in (
            ([1, 0], [1, 0]),
            ([1, 0], [0, 1]),
            ([1, 1], [0, 1]),
            ([0, 0], [0, 0]),
            ([1, 0, 0, 0], [1, 0, 1, 1]),
        )
    ]

    def prune(d):
        optuna.logging.set_verbosity(optuna.logging.WARNING)
        study = optuna.create_study(
            direction="maximize" if d["maximize"] else "minimize",
            pruner=optuna.pruners.MedianPruner(n_startup_trials=d["startup"]),
        )
        for history in d["completed"]:
            study.add_trial(
                optuna.trial.create_trial(
                    value=0.0, intermediate_values=dict(enumerate(history))
                )
            )
        trial = study.ask()
        for step, value in enumerate(d["current"]):
            trial.report(value, step)
        return bool(trial.should_prune())

    yield "optuna-median", prune, [
        {"completed": prior, "current": current, "startup": s, "maximize": m}
        for prior, current in (
            ([], [0]),
            ([[1, 2], [3, 4]], [0, 7]),
            ([[1], [4, 3]], [3, 3]),
            ([[1]], []),
            ([[0]], [0]),
        )
        for s in (0, 2)
        for m in (True, False)
    ]
    vocab = spacy.blank("en").vocab

    def spans(d):
        doc = Doc(vocab, words=["x"] * max((end for _, end in d["spans"]), default=0))
        return [
            [s.start, s.end] for s in filter_spans([doc[a:b] for a, b in d["spans"]])
        ]

    rng = random.Random(42)
    yield "spacy-filter-spans", spans, [
        {"spans": a} for a in ([], [[2, 4], [1, 3]], [[0, 4], [0, 4], [0, 1], [4, 5]])
    ] + [
        {"spans": sorted([sorted(rng.sample(range(20), 2)) for _ in range(12)])}
        for _ in range(10)
    ]
    yield "gensim-cossim", lambda d: cossim(d["a"], d["b"]), [
        {"a": a, "b": b}
        for a in ([], [[0, 2]], [[1, 1], [1, 2], [3, -1]])
        for b in ([], [[0, -1]], [[1, 2], [3, 1]])
    ]
    yield "librosa-mel", lambda d: librosa.hz_to_mel(d["hz"], htk=d["htk"]).tolist(), [
        {"hz": a, "htk": h}
        for a in ([], [0, 440], [999.99, 1000, 1000.01, 20000])
        for h in (True, False)
    ]


def data_cases():
    from sqlglot import exp
    import petl
    from altair.utils import parse_shorthand
    from plotly.colors import sample_colorscale
    from bokeh.palettes import linear_palette
    from folium.utilities import get_bounds
    from geopy.distance import great_circle
    from shapely import LineString, line_interpolate_point

    yield "sqlglot-identifiers", lambda d: ".".join(
        exp.to_identifier(p, quoted=True).sql(dialect=d["dialect"]) for p in d["parts"]
    ), [
        {"parts": parts, "dialect": dialect}
        for parts in (["select"], ["a.b", "名"], ['a"`]', "my table"])
        for dialect in ("mysql", "postgres", "tsql")
    ]
    yield "petl-cut", lambda d: list(
        petl.cut([d["header"], *d["rows"]], *d["fields"])
    ), [
        {"header": ["a", "b", "b"], "rows": rows, "fields": fields}
        for rows in ([], [[0, False, "next"], ["x"], []])
        for fields in (["a"], ["b", "a"], ["b", "b"])
    ]
    yield "altair-shorthand", lambda d: parse_shorthand(d["shorthand"]), [
        {"shorthand": s}
        for s in (
            "name",
            "name:N",
            "count():Q",
            "min(x):Q",
            "max(x):O",
            "sum(x)",
            "year(d):T",
            "yearmonth(d):O",
            "shape:G",
            "mean(個数):Q",
        )
    ]

    def sample(d):
        scale = [[v, "rgb({},{},{})".format(*rgb)] for v, rgb in d["stops"]]
        return sample_colorscale(scale, d["points"], colortype="tuple")

    yield "plotly-colorscale", sample, [
        {
            "stops": [[0, [0, 0, 1]], [0.25, [20, 200, 5]], [1, [0, 255, 255]]],
            "points": p,
        }
        for p in ([0], [1], [0.25, 0.26, 0.9], [1, 0, 1])
    ]
    yield "bokeh-linear-palette", lambda d: list(
        linear_palette(d["palette"], d["count"])
    ), [{"palette": list("abcdefghi"), "count": n} for n in range(10)]
    yield "folium-bounds", lambda d: get_bounds(d["locations"], lonlat=d["lonlat"]), [
        {"locations": a, "lonlat": f}
        for a in ([], [3, 1], [[4, -1], [1, 8]], [[[1, 4, 5]], [[5, 2, 3]]])
        for f in (True, False)
    ]
    yield "geopy-great-circle", lambda d: great_circle(d["from"], d["to"]).km, [
        {"from": a, "to": b}
        for a, b in (
            ([0, 0], [0, 0]),
            ([0, 0], [0, 180]),
            ([80, -179], [80, 179]),
            ([-90, 3], [90, -9]),
            ([10, 10], [10.0000001, 10]),
        )
    ]

    def point(d):
        p = line_interpolate_point(
            LineString(d["vertices"]), d["distance"], normalized=d["normalized"]
        )
        return [p.x, p.y]

    yield "shapely-interpolate", point, [
        {"vertices": [[0, 0], [0, 0], [3, 4], [3, 6]], "distance": n, "normalized": f}
        for n in (-10, -1, -0.5, 0, 0.5, 1, 5, 8)
        for f in (True, False)
    ]


def service_cases():
    from scrapy.utils._sitemap import Sitemap
    from w3lib.url import url_query_cleaner
    from boto3.dynamodb.types import TypeSerializer
    from docker.utils import parse_repository_tag
    from kubernetes.utils.quantity import parse_quantity
    from ansible.utils.vars import merge_hash
    from coverage.numbits import nums_to_numbits
    from sphinx.util.matching import patfilter
    from black.ranges import sanitized_lines
    from isort.sorting import naturally

    yield "scrapy-sitemap", lambda d: list(Sitemap(d["xml"].encode())), [
        {"xml": x}
        for x in (
            "<urlset/>",
            "<sitemapindex><sitemap><loc> a </loc></sitemap><sitemap><lastmod>x</lastmod></sitemap></sitemapindex>",
            '<urlset xmlns="urn:s" xmlns:x="urn:x"><url><loc>a&amp;b</loc><x:link rel="alternate" href="/ja"/><x:link rel="other" href="/en"/></url></urlset>',
            "<urlset><url><loc/><priority>0.8</priority></url><url><loc>東京</loc></url></urlset>",
        )
    ]
    yield "w3lib-query-cleaner", lambda d: url_query_cleaner(
        d["url"],
        d["keys"],
        remove=d["remove"],
        unique=d["unique"],
        keep_fragments=d["keep_fragment"],
    ), [
        {
            "url": "/p?name&x=%20&name=雪&&x=7#x",
            "keys": k,
            "remove": r,
            "unique": u,
            "keep_fragment": f,
        }
        for k in ([], ["name"], ["x"])
        for r in (True, False)
        for u in (True, False)
        for f in (True, False)
    ]
    yield "boto3-dynamodb-types", lambda d: TypeSerializer().serialize(d["value"]), [
        {"value": v}
        for v in (
            None,
            True,
            False,
            12,
            -10,
            2 ** 63 + 3,
            "",
            [],
            {},
            {"v": [{"x": "東京"}, 2, None]},
        )
    ]
    yield "docker-image-reference", lambda d: parse_repository_tag(d["image"]), [
        {"image": s}
        for s in (
            "",
            "ubuntu",
            "localhost:5000/image",
            "r:5000/p:x",
            "alpine@sha256:dead",
            "a:b@c:d",
            "a:",
            "a/b/c",
        )
    ]

    def quantity(d):
        value = parse_quantity(d["text"])
        return format(value.normalize(), "f") if value else "0"

    yield "kubernetes-quantity", quantity, [
        {"text": v}
        for v in (
            "0",
            "-0m",
            ".25",
            "1.50Ki",
            "500m",
            "1000u",
            "-10n",
            "12M",
            "0.001G",
            "1Ei",
            "2k",
            "9Pi",
            "+2.0",
        )
    ]
    yield "ansible-merge", lambda d: merge_hash(
        d["base"], d["overlay"], recursive=True, list_merge=d["policy"]
    ), [
        {"base": a, "overlay": b, "policy": p}
        for a, b in (
            ({}, {"key": "one"}),
            ({"x": ["a"], "v": True}, {"x": ["a"], "v": 1}),
            ({"nested": {"x": ["a"]}}, {"nested": {"x": ["a"]}}),
            ({"x": ["b", "a", "a"], "v": 1}, {"x": ["c", "a", "c"], "v": {"a": 2}}),
        )
        for p in ("replace", "keep", "append", "prepend", "append_rp", "prepend_rp")
    ]
    yield "coverage-line-bits", lambda d: list(nums_to_numbits(d["lines"])), [
        {"lines": v} for v in ([], [0], [7, 8, 9], [8, 8, 0], [16, 255])
    ]
    yield "sphinx-path-filter", lambda d: patfilter(d["paths"], d["pattern"]), [
        {"paths": ["", "a", ".a", "a/b", "a/b/c", "a/雪.md", "[x]"], "pattern": p}
        for p in ("", "?", "*", "**", "a/*", "a/**", "a/?.md", "**/*.md", "a/**/c")
    ]
    yield "black-line-ranges", lambda d: list(
        sanitized_lines([tuple(bounds) for bounds in d["ranges"]], d["source"])
    ), [
        {"source": s, "ranges": [[-4, 1], [1, 2], [4, 9], [4, 2], [1, 2]]}
        for s in ("", "a", "a\n", "a\nb\n", "a\r\nb\nc\nd", "\n\n")
    ]
    yield "isort-natural", lambda d: naturally(d["names"], reverse=d["reverse"]), [
        {"names": v, "reverse": r}
        for r in (True, False)
        for v in (
            [],
            ["a", "A", "a1", "a0001", "a9", "a10"],
            ["10a", "002b", "a00", "a", "01", "1", ""],
            ["foo100b", "foo99a", "foo1a20", "foo1a3"],
        )
    ]


def media_cases():
    from pydub import AudioSegment
    from pydub.silence import detect_silence
    from mutagen.id3 import BitPaddedInt
    import chess
    from lxml.etree import QName

    def silent(d):
        samples = array("h", d["samples"])
        if sys.byteorder != "little":
            samples.byteswap()
        audio = AudioSegment(
            data=samples.tobytes(), sample_width=2, frame_rate=d["rate"], channels=1
        )
        return detect_silence(audio, d["window"], d["dbfs"], d["step"])

    yield "pydub-silence", silent, [
        {"samples": samples, "rate": rate, "window": w, "step": s, "dbfs": -35}
        for samples, rate in (
            ([], 1000),
            ([0] * 12, 4000),
            ([0, 0, -32768, 0, 0, 0, 0, 32000, 0, 0, 0], 1000),
        )
        for w in (1, 2, 4)
        for s in (1, 3)
    ]
    yield "mutagen-syncsafe", lambda d: list(
        BitPaddedInt.to_str(d["value"], width=d["width"], bigendian=d["big_endian"])
    ), [
        {"value": v, "width": w, "big_endian": b}
        for v, w in ((0, 1), (127, 1), (128, 2), (16383, 4), (2 ** 49 + 123, 8))
        for b in (True, False)
    ]

    def attacks(d):
        board = chess.Board.empty()
        board.set_board_fen(d["placement"])
        return [
            chess.square_name(s) for s in board.attacks(chess.parse_square(d["square"]))
        ]

    yield "chess-attacks", attacks, [
        {"placement": fen, "square": sq}
        for fen in (chess.STARTING_BOARD_FEN, "8/4b3/8/3Qk3/2P5/8/6p1/8")
        for sq in ("a1", "b1", "c1", "d1", "e1", "g2", "d5", "e7", "e5", "f6", "h8")
    ]
    yield "lxml-qname", lambda d: [
        QName(d["name"]).namespace,
        QName(d["name"]).localname,
    ], [
        {"name": s}
        for s in (
            "tag",
            "_a.2",
            "{urn:w}id",
            "{}local",
            "{urn:日本}x",
            "{https://example.org/ns}ref-2",
        )
    ]


def cases():
    yield from model_cases()
    yield from data_cases()
    yield from service_cases()
    yield from media_cases()


# These inputs exceed the declared Rust representation or resource bounds.
BOUNDARIES = {
    "hf-weight-shards": [{"tensors": [["a", 1], ["a", 2]], "limit": 4}],
    "datasets-shard": [{"rows": [0], "count": 0, "index": 0, "contiguous": False}],
    "imblearn-gmean": [{"truth": [0], "prediction": [2]}],
    "spacy-filter-spans": [{"spans": [[2, 2]]}],
    "gensim-cossim": [{"a": [[0, 0]], "b": [[0, 1]]}],
    "librosa-mel": [{"hz": [-1], "htk": False}],
    "sqlglot-identifiers": [{"parts": [], "dialect": "mysql"}],
    "petl-cut": [
        {"header": ["x"], "rows": [[1]], "fields": ["x", "x"]},
        {"header": ["x"], "rows": [[1]], "fields": ["missing"]},
    ],
    "altair-shorthand": [{"shorthand": "x:Z"}],
    "plotly-colorscale": [{"stops": [[0, [0, 0, 0]], [0, [1, 1, 1]]], "points": [0]}],
    "bokeh-linear-palette": [{"palette": ["red"], "count": 2}],
    "folium-bounds": [{"locations": [1], "lonlat": False}],
    "geopy-great-circle": [{"from": [91, 0], "to": [0, 0]}],
    "shapely-interpolate": [{"vertices": [[1, 2]], "distance": 0, "normalized": True}],
    "scrapy-sitemap": [{"xml": "<urlset>"}, {"xml": "<other/>"}],
    "boto3-dynamodb-types": [{"value": 1.2}],
    "kubernetes-quantity": [{"text": "1mi"}, {"text": "1e4"}, {"text": "4..2"}],
    "coverage-line-bits": [{"lines": [8388608]}],
    "sphinx-path-filter": [{"paths": ["a"], "pattern": "[ab]"}],
    "isort-natural": [{"names": ["x١"], "reverse": False}],
    "pydub-silence": [
        {"samples": [], "rate": 44100, "window": 2, "step": 1, "dbfs": -40}
    ],
    "mutagen-syncsafe": [{"value": 128, "width": 1, "big_endian": True}],
    "chess-attacks": [{"placement": "11/8/8/8/8/8/8/8", "square": "a8"}],
    "lxml-qname": [{"name": "a:b"}, {"name": "1name"}],
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", help="select one crate by name")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    for pin in (root / "tests/requirements-applied.txt").read_text().splitlines():
        name, release = pin.split("==")
        if version(name) != release:
            raise RuntimeError(
                f"Install {pin} to compare against the documented release"
            )
    readmes = {
        f.read_text().splitlines()[0]: f for f in (root / "ports").glob("*/*/README.md")
    }
    comparisons = boundaries = ports = 0
    for crate, reference, fixtures in cases():
        if args.port and args.port != crate:
            continue
        contents = readmes[f"# {crate}"].read_text()
        sample = json.loads(re.search(r"-d '(.+)' ", contents)[1])
        documented = json.loads(re.search(r"```json\n(.+?)\n```", contents, re.S)[1])
        path = re.search(r"http://127\.0\.0\.1:\d+(/[^\s]+)", contents)[1]
        with server(crate) as base:
            for index, payload in enumerate([sample, *fixtures]):
                expected = reference(payload)
                status, _, body = fetch(
                    base + path,
                    {"Content-Type": "application/json"},
                    json.dumps(payload).encode(),
                )
                actual = json.loads(body)
                assert status == 200 and equivalent(actual, expected), (
                    crate,
                    payload,
                    expected,
                    status,
                    actual,
                )
                if index == 0:
                    assert equivalent(documented, expected), (
                        crate,
                        documented,
                        expected,
                    )
                comparisons += 1
            for payload in BOUNDARIES.get(crate, []):
                status, media_type, body = fetch(
                    base + path,
                    {"Content-Type": "application/json"},
                    json.dumps(payload).encode(),
                )
                assert (
                    status == 422
                    and media_type == "application/json"
                    and json.loads(body)["error"]
                ), (
                    crate,
                    payload,
                    status,
                    body,
                )
                boundaries += 1
        ports += 1
        print(f"{crate}: {len(fixtures)+1} comparisons")
    if not ports:
        parser.error(f"Unknown port: {args.port}")
    if not args.port:
        assert ports == 30, ports
    print(
        f"{ports} ports: {comparisons} comparisons and {boundaries} boundary checks passed"
    )


if __name__ == "__main__":
    main()
