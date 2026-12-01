"""Compare 30 standalone Rust API subsets with pinned Python libraries."""
from datetime import datetime, timezone, date
from itertools import product
import io
import json
import os

from library_comparisons import run_comparisons


def interval_fire(p):
    from apscheduler.triggers.interval import IntervalTrigger

    def stamp(key):
        value = p.get(key)
        return (
            datetime.fromtimestamp(value, timezone.utc) if value is not None else None
        )

    trigger = IntervalTrigger(
        seconds=p["interval"],
        start_date=stamp("start"),
        end_date=stamp("end"),
        timezone=timezone.utc,
    )
    result = trigger.get_next_fire_time(stamp("previous"), stamp("now"))
    return int(result.timestamp()) if result is not None else None


def validate_record(p):
    from cerberus import Validator

    schema = {key: {"type": "integer", **rules} for key, rules in p["rules"].items()}
    return Validator(schema, allow_unknown=p["allow_unknown"]).validate(p["record"])


def window_updates(p):
    from h2.windows import WindowManager

    manager = WindowManager(max_window_size=p["initial"])
    result = []
    for size in p["chunks"]:
        manager.window_consumed(size)
        increment = manager.process_bytes(size)
        result.append((increment, manager.current_window_size))
    return result


def avro_record(p):
    from avro.schema import parse
    from avro.io import DatumWriter, BinaryEncoder

    schema = parse(
        json.dumps(
            {
                "type": "record",
                "name": "Sample",
                "fields": [
                    {"name": "id", "type": "long"},
                    {"name": "name", "type": "string"},
                    {"name": "scores", "type": {"type": "array", "items": "int"}},
                ],
            }
        )
    )
    output = io.BytesIO()
    DatumWriter(schema).write(p, BinaryEncoder(output))
    return list(output.getvalue())


def bit_fields(p):
    import bitstring

    tokens = [
        f"{'int' if signed else 'uint'}:{width}" for signed, width, _ in p["fields"]
    ]
    return list(
        bitstring.pack(
            ",".join(tokens), *(value for _, _, value in p["fields"])
        ).tobytes()
    )


def leaf_paths(p):
    from treelib import Tree

    tree = Tree()
    for identifier, parent in p["nodes"]:
        tree.create_node(identifier, identifier, parent=parent)
    return tree.paths_to_leaves()


def geohash_cell(p):
    import geohash2

    code = geohash2.encode(p["latitude"], p["longitude"], p["precision"])
    return (code, *geohash2.decode_exactly(code))


def kalman_series(p):
    from filterpy.kalman import predict, update

    x, variance = p["mean"], p["variance"]
    result = []
    for measurement in p["measurements"]:
        x, variance = predict(x, variance, Q=p["process"])
        x, variance = update(x, variance, measurement, p["noise"])
        result.append((float(x), float(variance)))
    return result


def week_interval(p):
    from luigi.date_interval import Week

    interval = Week.from_date(date.fromisoformat(p["date"]))
    return [str(interval), interval.date_a.isoformat(), interval.date_b.isoformat()]


def cases():
    os.environ["KERAS_BACKEND"] = "numpy"
    import tomlkit
    from google.api_core import path_template
    from requests_toolbelt.multipart.encoder import MultipartEncoder
    from pika.spec import Basic
    import msgpack
    import base58
    from unidecode import unidecode
    from terminaltables import AsciiTable
    from sacrebleu import sentence_bleu
    from seqeval.metrics.sequence_labeling import get_entities
    import pronouncing
    import polyline
    from keras.utils import pad_sequences
    from imageio.core.util import image_as_uint
    from music21 import chord
    from emcee.autocorr import function_1d
    import numpy as np
    import skfuzzy
    from tslearn.metrics import dtw
    from lmfit.lineshapes import gaussian
    import pydash
    from dulwich.objects import Blob

    yield "apscheduler-interval", interval_fire, [
        {"start": 100, "now": 40, "interval": 7},
        {"start": 100, "now": 120, "interval": 10, "end": 120},
        {"start": 0, "now": 500, "previous": 100, "interval": 1},
        {"start": 1, "now": 11, "interval": 3, "end": 11},
    ]
    yield "cerberus-integer-schema", validate_record, [
        {
            "rules": {"age": {"required": True, "min": 0, "max": 120}},
            "record": {},
            "allow_unknown": False,
        },
        {
            "rules": {"age": {"required": True, "min": 0, "max": 120}},
            "record": {"age": 0},
            "allow_unknown": False,
        },
        {
            "rules": {"age": {"required": True, "min": 0, "max": 120}},
            "record": {"age": 121},
            "allow_unknown": False,
        },
        {
            "rules": {"age": {"required": True, "min": 0, "max": 120}},
            "record": {"age": None},
            "allow_unknown": False,
        },
        {
            "rules": {"age": {"required": True, "min": 0, "max": 120}},
            "record": {"age": True},
            "allow_unknown": False,
        },
        {
            "rules": {"age": {"required": True, "min": 0, "max": 120}},
            "record": {"age": 3.5},
            "allow_unknown": False,
        },
        {
            "rules": {"age": {"required": True, "min": 0, "max": 120}},
            "record": {"age": "4"},
            "allow_unknown": False,
        },
        {
            "rules": {"age": {"required": True, "min": 0, "max": 120}},
            "record": {"age": 2, "x": 0},
            "allow_unknown": False,
        },
        {"rules": {}, "record": {"x": 1}, "allow_unknown": True},
    ]
    yield "tomlkit-basic-string", lambda p: tomlkit.string(p["value"]).as_string(), [
        {"value": ""},
        {"value": "é🙂"},
        {"value": '"a\\b"'},
        {"value": "\x08\x0c\r\t"},
        {
            "value": "\x00\x01\x02\x03\x04\x05\x06\x07\x08\t\n"
            "\x0b"
            "\x0c"
            "\r"
            "\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c"
            "\x1d"
            "\x1e"
            "\x1f\x7f"
        },
    ]
    yield "google-resource-path", lambda p: path_template.expand(
        p["template"], *p["positional"], **p["named"]
    ), [
        {"template": "a/**", "named": {}, "positional": ["b/c"]},
        {"template": "{x}/{x}", "named": {"x": "日本"}, "positional": []},
        {"template": "a/b", "named": {}, "positional": []},
    ]
    yield "toolbelt-multipart", lambda p: MultipartEncoder(
        fields=[tuple(f) for f in p["fields"]], boundary=p["boundary"]
    ).to_string().decode(), [
        {"boundary": "X", "fields": []},
        {"boundary": "ab12", "fields": [["x", ""], ["x", "A\r\nB"]]},
    ]
    yield "h2-window-updates", window_updates, [
        {"initial": 3, "chunks": [0, 1, 3, 0]},
        {"initial": 4096, "chunks": [1024, 1024, 0, 512, 1536]},
        {"initial": 1, "chunks": [1, 0]},
        {"initial": 8, "chunks": []},
    ] + [{"initial": n, "chunks": [1] * (n * 2)} for n in range(1, 17)]
    yield "pika-basic-ack", lambda p: list(
        b"".join(
            Basic.Ack(delivery_tag=p["delivery_tag"], multiple=p["multiple"]).encode()
        )
    ), [
        {"delivery_tag": 0, "multiple": False},
        {"delivery_tag": 4294967296, "multiple": True},
        {"delivery_tag": 65535, "multiple": False},
    ]
    yield "msgpack-pack", lambda p: list(
        msgpack.packb(p["value"], use_bin_type=True)
    ), [
        {"value": -33},
        {"value": -32},
        {"value": -129},
        {"value": -128},
        {"value": -32769},
        {"value": 0},
        {"value": 127},
        {"value": 128},
        {"value": 255},
        {"value": 256},
        {"value": 65536},
        {"value": 4294967296},
        {"value": 0.5},
        {"value": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"},
        {"value": [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]},
        {"value": []},
    ] + [
        {"value": v}
        for v in (
            -(2 ** 63),
            -2147483649,
            2 ** 64 - 1,
            "a" * 255,
            "a" * 256,
            "a" * 65536,
            [None] * 16,
        )
    ]
    yield "avro-record", avro_record, [
        {"id": 0, "name": "", "scores": []},
        {"id": 2147483648, "name": "日本語", "scores": [-2147483648, 2147483647]},
    ]
    yield "bitstring-pack", bit_fields, [
        {"fields": []},
        {"fields": [[True, 1, -1]]},
        {"fields": [[False, 9, 511], [True, 3, -4]]},
    ]
    yield "base58-check", lambda p: base58.b58encode_check(
        bytes(p["payload"])
    ).decode(), [
        {"payload": payload}
        for payload in ([], [0], [0, 0], [255], [0, 0, 1, 0], list(range(64)))
    ]
    yield "unidecode-ascii", lambda p: unidecode(p["text"]), [
        {"text": ""},
        {"text": "Ångström"},
        {"text": "中文"},
        {"text": "한국어"},
        {"text": "👩\u200d🌾"},
        {"text": "яѣ"},
        {"text": "A\x00B"},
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
    yield "terminaltables-ascii", lambda p: AsciiTable(p["rows"]).table, [
        {"rows": [["a"]]},
        {"rows": [["", "x"], ["12", ""]]},
        {"rows": [["x"], ["a"], ["abcdef"]]},
    ]
    yield "treelib-leaf-paths", leaf_paths, [
        {"nodes": [["r", None]]},
        {"nodes": []},
        {"nodes": [["r", None], ["b", "r"], ["a", "r"], ["x", "b"], ["y", "b"]]},
    ]
    yield "sacrebleu-sentence", lambda p: sentence_bleu(
        p["hypothesis"],
        [p["reference"]],
        tokenize="none",
        smooth_method="exp",
        use_effective_order=True,
    ).score, [
        {"hypothesis": "", "reference": "a"},
        {"hypothesis": "a", "reference": ""},
        {"hypothesis": "a", "reference": "a"},
        {"hypothesis": "a a a", "reference": "a b"},
        {"hypothesis": "A b C d", "reference": "a b c d"},
        {"hypothesis": "the blue boat sails", "reference": "the big boat sails"},
    ] + [
        {"hypothesis": "a\x1cb", "reference": "a b"},
        {"hypothesis": "a a a a", "reference": "a b c d"},
    ]
    yield "seqeval-entities", lambda p: get_entities(p["tags"]), [
        {"tags": []},
        {"tags": ["I-X", "E-X"]},
        {"tags": ["B-X", "I-Y", "E-Z", "S-X"]},
        {"tags": ["O", "E-X", "B-Y"]},
        {"tags": ["B-A-B", "I-A-B"]},
    ] + [
        {"tags": list(tags)}
        for tags in product(("O", "I-X", "B-X", "E-Y", "S-X"), repeat=3)
    ]
    yield "pronouncing-rhyme", lambda p: (
        pronouncing.rhyming_part(p["phones"]),
        pronouncing.stresses(p["phones"]),
    ), [
        {"phones": ""},
        {"phones": "K AE1 T"},
        {"phones": "S T R"},
        {"phones": "AA1 B EH2 N"},
        {"phones": "AH0   B"},
    ]
    yield "geohash2-cell", geohash_cell, [
        {"latitude": 0, "longitude": 0, "precision": 1},
        {"latitude": 90, "longitude": 180, "precision": 12},
        {"latitude": -90, "longitude": -180, "precision": 3},
        {"latitude": 51.5, "longitude": -0.12, "precision": 9},
        {"latitude": 0, "longitude": 45, "precision": 3},
    ]
    yield "polyline-encode", lambda p: polyline.encode(
        p["points"], precision=p["precision"]
    ), [
        {"points": [], "precision": 5},
        {"points": [[0, 0], [0, 0]], "precision": 6},
        {"points": [[-0.5, 0.5], [0.5, -0.5]], "precision": 0},
        {"points": [[-90, -180], [90, 180]], "precision": 8},
    ] + [
        {"points": [[0.49999999999999994, -0.49999999999999994]], "precision": 0}
    ]
    yield "keras-pad-sequences", lambda p: pad_sequences(
        p["sequences"],
        maxlen=p["maxlen"],
        dtype="int64",
        padding=p["padding"],
        truncating=p["truncating"],
        value=p["value"],
    ).tolist(), [
        {
            "sequences": [[1, 2, 3, 4], [-2], [], [4, 5, 6]],
            "maxlen": 3,
            "padding": "pre",
            "truncating": "pre",
            "value": -1,
        },
        {
            "sequences": [[1, 2, 3, 4], [-2], [], [4, 5, 6]],
            "maxlen": 3,
            "padding": "pre",
            "truncating": "post",
            "value": -1,
        },
        {
            "sequences": [[1, 2, 3, 4], [-2], [], [4, 5, 6]],
            "maxlen": 3,
            "padding": "post",
            "truncating": "pre",
            "value": -1,
        },
        {
            "sequences": [[1, 2, 3, 4], [-2], [], [4, 5, 6]],
            "maxlen": 3,
            "padding": "post",
            "truncating": "post",
            "value": -1,
        },
    ]
    yield "imageio-quantize", lambda p: image_as_uint(
        np.array(p["pixels"], dtype="float64"), bitdepth=p["bits"]
    ).tolist(), [
        {"pixels": [0.001, 0.5, 0.9999, 1], "bits": 8},
        {"pixels": [0.001, 0.5, 0.9999, 1], "bits": 16},
    ]
    yield "music21-interval-vector", lambda p: chord.Chord(
        p["pitches"]
    ).intervalVector, [
        {"pitches": [60]},
        {"pitches": [60, 72, 67]},
        {"pitches": [60, 66]},
        {"pitches": [60, 63, 66, 69]},
        {"pitches": [60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71]},
    ]
    yield "emcee-autocorrelation", lambda p: function_1d(
        np.asarray(p["samples"])
    ).tolist(), [
        {"samples": [0, 1]},
        {"samples": [1, -1, 1, -1, 1]},
        {"samples": [3, 1, 4, 1, 5, 9]},
    ]
    yield "filterpy-kalman", kalman_series, [
        {
            "mean": 1,
            "variance": 0,
            "process": 1,
            "noise": 0.1,
            "measurements": [1, 1.5, 4, -2],
        },
        {"mean": 5, "variance": 1, "process": 0, "noise": 2, "measurements": []},
    ]
    yield "skfuzzy-triangle", lambda p: skfuzzy.trimf(
        np.asarray(p["samples"]), p["vertices"]
    ).tolist(), [
        {"vertices": [0, 0, 4], "samples": [-1, 0, 1, 2, 3, 4, 5]},
        {"vertices": [0, 4, 4], "samples": [-1, 0, 1, 2, 3, 4, 5]},
        {"vertices": [2, 2, 2], "samples": [-1, 0, 1, 2, 3, 4, 5]},
    ] + [
        {"vertices": [a, b, c], "samples": [-1, 0, 0.5, 1, 1.5, 2, 3]}
        for a, b, c in product(range(3), repeat=3)
        if a <= b <= c
    ]
    yield "tslearn-dtw", lambda p: float(dtw(p["first"], p["second"])), [
        {"first": [0], "second": [3, 4]},
        {"first": [1, 1, 2], "second": [1, 2]},
        {"first": [-1, 2, 3], "second": [3, -1, 4]},
    ]
    yield "lmfit-gaussian", lambda p: gaussian(
        np.array(p["x"]), amplitude=p["amplitude"], center=p["center"], sigma=p["sigma"]
    ).tolist(), [
        {"x": [1, 2, 3], "center": 2, "sigma": 2, "amplitude": -3},
        {"x": [0, 1], "center": 0, "sigma": 1e-08, "amplitude": 0.3},
    ]
    yield "pydash-group", lambda p: pydash.group_by(p["records"], p["field"]), [
        {"records": [], "field": "x"},
        {"records": [{"x": "", "v": [1]}, {"x": "日"}, {"x": ""}], "field": "x"},
    ]
    yield "luigi-iso-week", week_interval, [
        {"date": "2024-12-30"},
        {"date": "2020-02-29"},
        {"date": "2000-01-03"},
        {"date": "1999-12-31"},
    ]
    yield "dulwich-blob-id", lambda p: Blob.from_string(bytes(p["data"])).id.decode(), [
        {"data": data} for data in ([], [0], [255, 0, 127], list(range(256)))
    ]


BOUNDARIES = {
    "apscheduler-interval": [{"start": 0, "now": 0, "interval": 0}],
    "google-resource-path": [
        {"template": "{x}", "named": {}, "positional": []},
        {"template": "a/**", "named": {}, "positional": ["x/../b"]},
    ],
    "base58-check": [{"payload": [0] * 4097}],
    "toolbelt-multipart": [{"boundary": "x x", "fields": []}],
    "h2-window-updates": [{"initial": 2, "chunks": [3]}],
    "msgpack-pack": [{"value": {"a": 1}}],
    "bitstring-pack": [{"fields": [[True, 3, 4]]}, {"fields": [[False, 1, -1]]}],
    "terminaltables-ascii": [{"rows": [["a"], ["b", "c"]]}, {"rows": []}],
    "treelib-leaf-paths": [
        {"nodes": [["x", "missing"]]},
        {"nodes": [["a", None], ["a", "a"]]},
    ],
    "seqeval-entities": [{"tags": ["BAD"]}],
    "pronouncing-rhyme": [{"phones": "AA3 B"}],
    "geohash2-cell": [{"latitude": 91, "longitude": 0, "precision": 1}],
    "polyline-encode": [{"points": [], "precision": 9}],
    "keras-pad-sequences": [
        {
            "sequences": [[1]],
            "maxlen": 1,
            "padding": "left",
            "truncating": "post",
            "value": 0,
        }
    ],
    "imageio-quantize": [{"pixels": [-1], "bits": 8}],
    "music21-interval-vector": [{"pitches": [128]}],
    "emcee-autocorrelation": [{"samples": [2, 2]}, {"samples": []}],
    "filterpy-kalman": [
        {"mean": 0, "variance": 1, "process": 0, "noise": 0, "measurements": []}
    ],
    "skfuzzy-triangle": [{"vertices": [2, 0, 4], "samples": [1]}],
    "tslearn-dtw": [{"first": [], "second": [1]}],
    "lmfit-gaussian": [{"x": [0], "center": 0, "sigma": 0, "amplitude": 1}],
    "pydash-group": [{"records": [{}], "field": "x"}],
    "luigi-iso-week": [{"date": "2025-02-29"}],
}

if __name__ == "__main__":
    run_comparisons(cases, BOUNDARIES, "requirements-computing.txt", __doc__, 30)
