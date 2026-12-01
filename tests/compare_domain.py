"""Compare 30 Rust API subsets against their pinned Python implementations."""
import csv
import io
from itertools import product
import os
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch
from zipfile import ZipFile

from library_comparisons import run_comparisons


def unix_paths(p):
    from platformdirs.unix import Unix

    with patch.dict(os.environ, {"HOME": p["home"]}, clear=True):
        dirs = Unix(p.get("app"), version=p.get("version"))
        return [
            dirs.user_data_dir,
            dirs.user_config_dir,
            dirs.user_cache_dir,
            dirs.user_state_dir,
        ]


def discover_packages(p):
    from setuptools import find_packages

    with TemporaryDirectory() as directory:
        for name in p["files"]:
            file = Path(directory) / name
            file.parent.mkdir(parents=True, exist_ok=True)
            file.touch()
        return sorted(find_packages(directory))


def wheel_hash(p):
    from wheel.wheelfile import WheelFile

    with TemporaryDirectory() as directory:
        path = Path(directory) / "demo-1-py3-none-any.whl"
        with WheelFile(path, "w") as wheel:
            wheel.writestr("demo.py", p["text"].encode())
        with ZipFile(path) as archive:
            record = archive.read("demo-1.dist-info/RECORD").decode()
        row = next(r for r in csv.reader(io.StringIO(record)) if r[0] == "demo.py")
        return row[1], int(row[2])


def tiny_search(p):
    from tinydb import TinyDB, Query
    from tinydb.storages import MemoryStorage

    with TinyDB(storage=MemoryStorage) as db:
        db.insert_multiple(p["documents"])
        query = Query()
        for key in p["path"]:
            query = query[key]
        return db.search(query == p["value"])


def pptx_length(p):
    from pptx.util import Emu

    length = Emu(p["emu"])
    return length.inches, length.mm, length.pt, length.centipoints


def treatment(p):
    from patsy.contrasts import Treatment

    contrast = Treatment(p["reference"]).code_without_intercept(p["levels"])
    return contrast.matrix.astype(int).tolist(), contrast.column_suffixes


def graph_modularity(p):
    import community
    import networkx as nx

    graph = nx.Graph()
    partition = dict(enumerate(p["communities"]))
    graph.add_nodes_from(partition)
    graph.add_weighted_edges_from(p["edges"])
    return community.modularity(partition, graph)


def cases():
    import attrs
    import frontmatter
    import inflect
    import jiwer
    import mercantile
    import mkdocs.utils
    import numpy as np
    import webcolors
    from affine import Affine
    from astropy.coordinates import cartesian_to_spherical
    from barcode import EAN13
    from bson import ObjectId
    from frontmatter.default_handlers import JSONHandler
    from ftfy import fixes
    from graphviz.quoting import quote
    from gymnasium.spaces import MultiDiscrete
    from gymnasium.spaces.utils import flatten
    from kafka.partitioner.default import murmur2
    from natsort import natsorted
    from prompt_toolkit.document import Document
    from rouge_score.rouge_scorer import RougeScorer
    from s3transfer.utils import ChunksizeAdjuster
    from termcolor import colored
    from wcwidth import wcwidth
    from whoosh.analysis import NgramTokenizer
    from wordcloud.tokenization import process_tokens

    ordinal_engine = inflect.engine()
    rouge = RougeScorer(["rougeL"], use_stemmer=False)
    yield "attrs-boolean", lambda p: attrs.converters.to_bool(p["value"]), [
        {"value": "y"},
        {"value": "N"},
        {"value": "0"},
        {"value": 0},
        {"value": 1},
        {"value": False},
        {"value": True},
        {"value": "Off"},
        {"value": "YES"},
        {"value": "T"},
        {"value": "f"},
    ]
    yield "platformdirs-user-paths", unix_paths, [
        {"home": "/", "app": None, "version": "2"},
        {"home": "/tmp/user", "app": "デモ"},
        {"home": "/home/user/", "app": "app"},
    ]
    yield "setuptools-packages", discover_packages, [
        {"files": []},
        {
            "files": [
                "__init__.py",
                "ez_setup/__init__.py",
                "foo.bar/__init__.py",
                "a/__init__.py",
                "a/b/c/__init__.py",
            ]
        },
    ]
    yield "wheel-record-hash", wheel_hash, [
        {"text": ""},
        {"text": "日本語\n"},
        {"text": "\x00x"},
    ]
    yield "mkdocs-relative-url", lambda p: mkdocs.utils.get_relative_url(**p), [
        {"url": "/", "other": "/"},
        {"url": "a/b", "other": "a/../a"},
        {"url": "../../", "other": "index.md"},
        {"url": "", "other": "docs/"},
    ]
    yield "prompt-toolkit-position", lambda p: Document(
        p["text"]
    ).translate_index_to_position(p["index"]), [
        {"text": "a\n🙂\t", "index": 0},
        {"text": "a\n🙂\t", "index": 1},
        {"text": "a\n🙂\t", "index": 2},
        {"text": "a\n🙂\t", "index": 3},
        {"text": "a\n🙂\t", "index": 4},
    ]
    yield "termcolor-rgb", lambda p: colored(
        p["text"],
        tuple(p["foreground"]) if p.get("foreground") else None,
        tuple(p["background"]) if p.get("background") else None,
        force_color=True,
    ), [
        {"text": ""},
        {"text": "夜", "background": [0, 0, 0]},
        {"text": "abc", "foreground": [255, 0, 255]},
    ]
    yield "graphviz-dot-id", lambda p: quote(p["identifier"]), [
        {"identifier": ""},
        {"identifier": "Graph"},
        {"identifier": "α"},
        {"identifier": "-1."},
        {"identifier": ".2"},
        {"identifier": "<b>"},
        {"identifier": "x_y2"},
        {"identifier": 'say "ok"'},
        {"identifier": '\\"'},
    ]
    yield "frontmatter-json", lambda p: frontmatter.parse(
        p["text"], handler=JSONHandler()
    ), [
        {"text": " Plain text\n"},
        {"text": "{\n}\n"},
        {"text": '{\n"tags":["a","b"]\n}\n本文'},
        {"text": "{\nopen"},
        {"text": "preface\n{\n}\nbody"},
        {"text": "{\r\n}\r\nbody"},
    ]
    yield "tinydb-field-search", tiny_search, [
        {
            "documents": [{}, {"a": None}, {"a": "x"}, {"a": "x"}],
            "path": ["a"],
            "value": "x",
        },
        {"documents": [], "path": [""], "value": ""},
    ]
    yield "pymongo-objectid", lambda p: (
        int(ObjectId(p["hex"]).generation_time.timestamp()),
        list(ObjectId(p["hex"]).binary),
    ), [
        {"hex": "000000000000000000000000"},
        {"hex": "FFFFFFFFFFFFFFFFFFFFFFFF"},
        {"hex": "0102030405060708090A0B0C"},
    ]
    yield "kafka-key-hash", lambda p: murmur2(bytes(p["key"])), [
        {"key": [(250 + i * 29) % 256 for i in range(size)]} for size in range(16)
    ]
    yield "s3transfer-chunks", lambda p: ChunksizeAdjuster().adjust_chunksize(
        p["current"], p.get("size")
    ), [
        {"current": 1},
        {"current": 100000000000},
        {"current": 1, "size": 0},
        {"current": 5242880, "size": 52428800000},
        {"current": 5242880, "size": 52428800001},
    ]
    yield "whoosh-ngrams", lambda p: [
        t.text for t in NgramTokenizer(p["min"], p["max"])(p["text"])
    ], [
        {"text": "a b!", "min": 2, "max": 3},
        {"text": "", "min": 1, "max": 3},
        {"text": "a", "min": 2, "max": 3},
    ]
    yield "ftfy-typography", lambda p: fixes.fix_line_breaks(
        fixes.uncurl_quotes(p["text"])
    ), [
        {"text": ""},
        {"text": "‘x’\x85z"},
        {"text": "‚‛„‟"},
        {"text": "\r\r\n\n"},
        {"text": "漢\u2028字\u2029"},
    ]
    yield "inflect-ordinal", lambda p: ordinal_engine.ordinal(p["number"]), [
        {"number": -23},
        {"number": -13},
        {"number": -1},
        {"number": 0},
        {"number": 1},
        {"number": 2},
        {"number": 3},
        {"number": 4},
        {"number": 11},
        {"number": 12},
        {"number": 13},
        {"number": 21},
        {"number": 112},
    ]
    yield "wordcloud-frequencies", lambda p: process_tokens(
        p["words"], normalize_plurals=False
    )[0], [
        {"words": []},
        {"words": ["b", "B", "A", "a", "a", "as"]},
        {"words": ["", "x", ""]},
    ]
    yield "wcwidth-codepoints", lambda p: [wcwidth(c) for c in p["text"]], [
        {"text": ""},
        {"text": "\x00\x07\x7f"},
        {"text": "é"},
        {"text": "\u200d\ufeff️"},
        {"text": "\U0010ffff"},
        {"text": "·Ａ가"},
    ] + [
        {
            "text": "".join(
                chr(i)
                for i in range(start, min(start + 4096, 0x110000))
                if not 0xD800 <= i <= 0xDFFF
            )
        }
        for start in range(0, 0x110000, 4096)
    ]
    yield "webcolors-css3", lambda p: list(
        webcolors.hex_to_rgb(webcolors.name_to_hex(p["name"], spec="css3"))
    ), [
        {"name": "Red"},
        {"name": "aqua"},
        {"name": "CYAN"},
        {"name": "darkgray"},
        {"name": "grey"},
        {"name": "whitesmoke"},
    ] + [
        {"name": name} for name in webcolors.names(spec="css3")
    ]
    yield "barcode-ean13", lambda p: EAN13(p["digits"]).get_fullcode(), [
        {"digits": "000000000000"},
        {"digits": "9780306406157"},
        {"digits": "4006381333939"},
        {"digits": "999999999999"},
    ]
    yield "pptx-length", pptx_length, [
        {"emu": 0},
        {"emu": 1},
        {"emu": -1},
        {"emu": 126},
        {"emu": 127},
        {"emu": -128},
        {"emu": 360000},
    ]
    yield "natsort-integers", lambda p: natsorted(p["values"]), [
        {"values": []},
        {"values": ["", "002", "2", "0", "f", "f0", "A", "a"]},
        {"values": ["v1.10", "v1.2", "v01.002", "v"]},
    ]
    yield "mercantile-quadkey", lambda p: mercantile.quadkey(p["x"], p["y"], p["z"]), [
        {"x": 0, "y": 0, "z": 0},
        {"x": 0, "y": 1, "z": 1},
        {"x": 7, "y": 7, "z": 3},
        {"x": 4294967295, "y": 0, "z": 32},
    ]
    yield "affine-transform", lambda p: [
        list(Affine(*p["matrix"]) @ tuple(point)) for point in p["points"]
    ], [
        {"matrix": [0, 1, 0, -1, 0, 0], "points": [[1, 0], [0, 1]]},
        {"matrix": [1, 0, 0, 0, 1, 0], "points": []},
    ]
    yield "astropy-spherical", lambda p: [
        v.value for v in cartesian_to_spherical(p["x"], p["y"], p["z"])
    ], [
        {"x": 0, "y": 0, "z": 0},
        {"x": -1, "y": 0, "z": 0},
        {"x": 0, "y": -2, "z": 0},
        {"x": 0, "y": 0, "z": -3},
        {"x": 1, "y": 2, "z": 3},
        {"x": -2, "y": -4, "z": 1},
    ] + [
        {"x": x, "y": y, "z": z}
        for x, y, z in [
            *product((-3.0, 0.0, 0.25), repeat=3),
            (1, -1e-18, 0),
            (-1e-300, 1e-300, 1e-300),
        ]
    ]
    yield "patsy-treatment", treatment, [
        {"levels": ["one"], "reference": 0},
        {"levels": ["猫", "鳥"], "reference": 0},
        {"levels": ["a", "b", "c"], "reference": 2},
    ]
    yield "gymnasium-multidiscrete", lambda p: flatten(
        MultiDiscrete(p["sizes"], start=p.get("starts")),
        np.asarray(p["action"], dtype=np.int64),
    ).tolist(), [
        {"sizes": [1], "action": [0]},
        {"sizes": [2, 3], "starts": [-2, 4], "action": [-1, 6]},
        {"sizes": [4], "action": [1]},
    ]
    yield "rouge-l-score", lambda p: rouge.score(p["target"], p["prediction"])[
        "rougeL"
    ].fmeasure, [
        {"target": "", "prediction": ""},
        {"target": "A b A", "prediction": "b a b"},
        {"target": "Words, 123!", "prediction": "WORDS 123"},
        {"target": "京都", "prediction": "東京"},
    ]
    yield "jiwer-word-error", lambda p: jiwer.wer(p["reference"], p["hypothesis"]), [
        {"reference": "", "hypothesis": "a b"},
        {"reference": "", "hypothesis": ""},
        {"reference": "ONE   two", "hypothesis": "one two"},
        {"reference": "猫 が いる", "hypothesis": "犬 が いる"},
    ]
    yield "louvain-modularity", graph_modularity, [
        {"communities": ["a"], "edges": [[0, 0, 2]]},
        {"communities": ["a", "b"], "edges": [[0, 1, 1]]},
        {"communities": ["a", "a", "b"], "edges": [[0, 1, 0.5], [2, 2, 3]]},
    ]


BOUNDARIES = {
    "attrs-boolean": [{"value": "maybe"}, {"value": 2}],
    "platformdirs-user-paths": [{"home": "relative"}],
    "setuptools-packages": [{"files": ["../app/__init__.py"]}],
    "mkdocs-relative-url": [{"url": "//host", "other": ""}],
    "prompt-toolkit-position": [{"text": "", "index": 1}],
    "graphviz-dot-id": [{"identifier": "a\nb"}],
    "frontmatter-json": [{"text": "{\nxx\n}\nbody"}],
    "tinydb-field-search": [{"documents": [1], "path": ["a"], "value": "x"}],
    "pymongo-objectid": [{"hex": "xyz"}],
    "s3transfer-chunks": [{"current": 0}],
    "whoosh-ngrams": [{"text": "x", "min": 0, "max": 1}],
    "wordcloud-frequencies": [{"words": ["語"]}],
    "webcolors-css3": [{"name": "transparent"}],
    "barcode-ean13": [{"digits": "123"}, {"digits": "abcdefgh1234"}],
    "natsort-integers": [{"values": ["日"]}],
    "mercantile-quadkey": [{"x": 2, "y": 0, "z": 1}, {"x": 0, "y": 0, "z": 33}],
    "affine-transform": [{"matrix": [1e308, 0, 0, 0, 1, 0], "points": [[1e308, 0]]}],
    "patsy-treatment": [{"levels": [], "reference": 0}],
    "astropy-spherical": [{"x": 1e200, "y": 0, "z": 0}],
    "gymnasium-multidiscrete": [
        {"sizes": [2], "action": [2]},
        {"sizes": [65537], "action": [0]},
    ],
    "rouge-l-score": [{"target": "x " * 2049, "prediction": "a"}],
    "jiwer-word-error": [{"reference": "x\ty", "hypothesis": "x"}],
    "louvain-modularity": [
        {"communities": [], "edges": []},
        {"communities": ["a"], "edges": [[0, 1, 1]]},
    ],
}


if __name__ == "__main__":
    run_comparisons(cases, BOUNDARIES, "requirements-domain.txt", __doc__, 30)
