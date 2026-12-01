"""Compare the 60 development, protocol, format, language, science and media Rust ports."""
import io
import itertools
import tempfile

from autograd import grad
import backoff
import bencodepy
from blinker import ANY, Signal
from botocore.utils import calculate_tree_hash
from branca.colormap import LinearColormap
import cattrs
import cbor2
from colormath.color_diff_matrix import delta_e_cie1976
from construct import PascalString, PrefixedArray, VarInt
from crccheck.crc import Crc16Modbus, Crc16Xmodem, Crc32IsoHdlc
import dictdiffer
from diskcache import Deque
import dns.name
import docstring_parser
import dpath
import emoji
from flake8.utils import parse_files_to_codes_mapping
from geographiclib.geodesic import Geodesic
import h11
from hmmlearn.hmm import CategoricalHMM
import httpcore
import imagesize
from importlib_metadata import EntryPoint
from iniconfig import IniConfig
import jax
import jax.numpy as jnp
import langcodes
from limits import parse_many
from midiutil.MidiFile import frequencyTransform
import mistletoe
from mlxtend.frequent_patterns import apriori
import mypy.build
from mypy.util import get_mypy_comments
import numpy as np
from odf import teletype, text
import optax
import pandas as pd
from piexif.helper import UserComment
from properscoring import crps_ensemble
from pyasn1.codec.der.encoder import encode as der_encode
from pyasn1.type.univ import ObjectIdentifier
import pycountry
from pyod.models.mad import MAD
import pystache
from pysubs2.formats.subrip import SubripFormat
from pytransform3d.rotations import matrix_from_axis_angle
import pytweening
from rapidfuzz.distance import Indel
from rasterio.transform import from_origin
from rasterio.windows import from_bounds
from ruptures.costs import CostL2
from scikit_posthocs import sign_table
import semver
from slugify import slugify
import soundfile
from svgwrite.shapes import Polyline
from titlecase import titlecase
from tsfresh.feature_extraction import feature_calculators as fc
import utm
from virtualenv.discovery.py_spec import PythonSpec
from voluptuous import Clamp
import webencodings
from webob.byterange import Range
from xlrd.xldate import xldate_as_datetime
from xlwt.Utils import rowcol_to_cell

from library_comparisons import run_comparisons

jax.config.update("jax_enable_x64", True)
CRC = {"crc32": Crc32IsoHdlc, "modbus": Crc16Modbus, "xmodem": Crc16Xmodem}


def interpreter(p):
    spec = PythonSpec.from_string_spec(p["spec"])
    return {
        k: getattr(spec, k)
        for k in (
            "implementation",
            "major",
            "minor",
            "micro",
            "free_threaded",
            "architecture",
        )
    }


def entrypoint(p):
    ep = EntryPoint(name="example", value=p["value"], group="demo")
    return ep.module, ep.attr, ep.extras


def diff_maps(p):
    before, after = (dict(sorted(p[k].items())) for k in ("before", "after"))
    return list(dictdiffer.diff(before, after))


def chunked(p):
    connection = h11.Connection(h11.SERVER)
    connection.receive_data(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
    connection.next_event()
    connection.next_event()
    wire = connection.send(h11.Response(status_code=200, headers=[]))
    for s in p["chunks"]:
        wire += connection.send(h11.Data(data=s.encode()))
    return (wire + connection.send(h11.EndOfMessage())).decode()


def url_parts(p):
    url = httpcore.URL(p["url"])
    return url.scheme.decode(), url.host.decode(), url.port, url.target.decode()


def content_range(p):
    r = Range.parse(p["range"]).content_range(p["length"])
    return str(r) if r is not None else None


def expo_values(p):
    sequence = backoff.expo(base=p["base"], factor=p["factor"], max_value=p.get("cap"))
    next(sequence)
    return list(itertools.islice(sequence, p["count"]))


def subscribers(p):
    signal = Signal()
    receivers = {}
    for name, sender in p["subscriptions"]:
        receiver = receivers.setdefault(name, lambda sender, name=name: name)
        signal.connect(receiver, ANY if sender is None else sender, weak=False)
    return sorted(fn(p["sender"]) for fn in signal.receivers_for(p["sender"]))


def deque_ops(p):
    with tempfile.TemporaryDirectory() as directory:
        queue = Deque(directory=directory, maxlen=p["capacity"])
        try:
            for operation, value in p["operations"]:
                getattr(queue, operation)(value)
            return list(queue)
        finally:
            queue.cache.close()


def encoding_name(p):
    entry = webencodings.lookup(p["label"])
    return entry.name if entry else None


def odf_text(p):
    paragraph = text.P()
    for run in p["runs"]:
        if run == "tab":
            paragraph.addElement(text.Tab())
        elif run == "break":
            paragraph.addElement(text.LineBreak())
        elif "spaces" in run:
            paragraph.addElement(text.S(c=run["spaces"]))
        else:
            paragraph.addText(run["text"])
    return teletype.extractText(paragraph)


def sorted_tree(value):
    if isinstance(value, dict):
        return {k: sorted_tree(value[k]) for k in sorted(value)}
    if isinstance(value, list):
        return list(map(sorted_tree, value))
    return value


def doc_params(p):
    doc = docstring_parser.parse(
        p["text"], style=docstring_parser.DocstringStyle.GOOGLE
    )
    return (
        doc.short_description,
        [(a.arg_name, a.type_name, a.description) for a in doc.params],
    )


def country_name(p):
    code = p["code"].upper()
    key = "numeric" if code.isdigit() else "alpha_2" if len(code) == 2 else "alpha_3"
    entry = pycountry.countries.get(**{key: code})
    return entry.name if entry else None


def adam(p):
    optimizer = optax.adam(p["learning_rate"])
    state = optimizer.init(jnp.array(0.0, dtype=jnp.float64))
    result = []
    for g in p["gradients"]:
        update, state = optimizer.update(jnp.array(g, dtype=jnp.float64), state)
        result.append(float(update))
    return result


def poly_grad(p):
    derivative = grad(
        lambda x: sum(c * x ** i for i, c in enumerate(p["coefficients"]))
    )
    return [float(derivative(float(x))) for x in p["points"]]


def hmm_score(p):
    model = CategoricalHMM(n_components=len(p["start"]))
    model.startprob_, model.transmat_, model.emissionprob_ = (
        np.array(p[k]) for k in ("start", "transition", "emission")
    )
    return float(model.score(np.asarray(p["observations"]).reshape(-1, 1)))


def features(p):
    x = np.asarray(p["values"])
    return [
        float(fc.absolute_sum_of_changes(x)),
        int(fc.number_crossing_m(x, p["threshold"])),
        int(fc.longest_strike_above_mean(x)),
    ]


def itemsets(p):
    items = sorted(set(itertools.chain.from_iterable(p["transactions"])))
    data = pd.DataFrame(
        [[k in row for k in items] for row in p["transactions"]],
        columns=items,
        dtype=bool,
    )
    result = apriori(
        data, min_support=p["min_support"], max_len=p["max_size"], use_colnames=True
    )
    pairs = [(sorted(row.itemsets), row.support) for row in result.itertuples()]
    return sorted(pairs, key=lambda pair: (len(pair[0]), pair[0]))


def raster_window(p):
    window = from_bounds(*p["bounds"], transform=from_origin(*p["origin"], *p["pixel"]))
    return [window.col_off, window.row_off, window.width, window.height]


def color_ramp(p):
    ramp = LinearColormap(
        [tuple(x / 255 for x in c) for c in p["colors"]], index=p["stops"]
    )
    return [ramp.rgba_bytes_tuple(x) for x in p["values"]]


def pcm_bytes(p):
    buffer = io.BytesIO()
    soundfile.write(
        buffer,
        np.asarray(p["frames"], dtype=np.int16),
        44100,
        format="RAW",
        subtype="PCM_16",
        endian="LITTLE",
    )
    return list(buffer.getvalue())


def cases():
    yield "virtualenv-interpreter-spec", interpreter, [
        {"spec": "3.11"},
        {"spec": "pypy3.10"},
        {"spec": "python3.13t"},
        {"spec": "python3"},
    ]
    yield "entrypoint-components", entrypoint, [
        {"value": "pkg"},
        {"value": "a.b:c"},
        {"value": "mod [one]"},
    ]
    yield "semver-bump", lambda p: str(
        getattr(semver.Version.parse(p["version"]), "bump_" + p["part"])()
    ), [
        {"version": "0.2.9+build", "part": "major"},
        {"version": "0.2.9+build", "part": "minor"},
        {"version": "0.2.9+build", "part": "patch"},
    ]
    yield "mypy-file-directives", lambda p: get_mypy_comments(p["source"]), [
        {"source": ""},
        {"source": " # mypy: strict"},
        {"source": "# mypy:no"},
        {"source": "# mypy: \r\n"},
    ]
    yield "flake8-file-codes", lambda p: parse_files_to_codes_mapping(p["text"]), [
        {"text": ""},
        {"text": "foo.py: E1"},
        {"text": " a.py: F4, W2,\n\nb.py: E1"},
    ]
    yield "iniconfig-sections", lambda p: dict(
        IniConfig("memory.ini", data=p["text"]).sections
    ), [{"text": "# comment\n[x]\na = value"}, {"text": "[Empty]"}, {"text": ""}]
    yield "dictdiffer-map-operations", diff_maps, [
        {"before": {}, "after": {}},
        {"before": {}, "after": {"z": "v", "a": "j"}},
        {"before": {"a": "猫"}, "after": {"a": "猫"}},
    ]
    yield "dpath-search", lambda p: sorted(
        dpath.search(p["document"], p["pattern"], yielded=True)
    ), [
        {"document": {"x": None}, "pattern": "x"},
        {"document": {}, "pattern": "*"},
        {"document": {"a": 3}, "pattern": "a/b"},
    ]
    yield "voluptuous-clamp", lambda p: [
        Clamp(min=p.get("minimum"), max=p.get("maximum"))(v) for v in p["values"]
    ], [
        {"values": [-1, 2], "minimum": 0},
        {"values": [], "maximum": 2},
        {"values": [4]},
    ]
    yield "cattrs-typed-pairs", lambda p: cattrs.structure(
        p["pairs"], list[tuple[int, int]]
    ), [{"pairs": []}, {"pairs": [[" 02 ", "0"]]}]
    yield "h11-chunked-response", chunked, [
        {"chunks": []},
        {"chunks": ["", "ab\r\n", "xxxxxxxxxxxxxxxx"]},
    ]
    yield "httpcore-url-parts", url_parts, [
        {"url": "http://x"},
        {"url": "http://x:80"},
        {"url": "https://a.b/?x=%20"},
        {"url": "http://x/a"},
    ]
    yield "webob-content-range", content_range, [
        {"range": "bytes=-3", "length": 7},
        {"range": "bytes=-20", "length": 7},
        {"range": "bytes=0-", "length": 7},
        {"range": "bytes=20-22", "length": 7},
        {"range": "bytes=0-0", "length": 7},
    ]
    yield "limits-rate-spec", lambda p: [
        (x.amount, x.multiples, x.GRANULARITY.name, x.get_expiry())
        for x in parse_many(p["limits"])
    ], [{"limits": "10/second"}, {"limits": "4 per day"}, {"limits": "2/3 minutes"}]
    yield "backoff-exponential", expo_values, [
        {"base": 1, "factor": 3, "count": 4},
        {"base": 3, "factor": 2, "count": 0},
        {"base": 2, "factor": 10, "cap": 3, "count": 4},
    ]
    yield "blinker-subscribers", subscribers, [
        {"subscriptions": [], "sender": "a"},
        {"subscriptions": [["x", "a"], ["y", "b"]], "sender": "b"},
    ]
    yield "botocore-tree-hash", lambda p: calculate_tree_hash(
        io.BytesIO("".join(p["segments"]).encode())
    ), [{"segments": []}, {"segments": ["猫", "abc"]}] + [
        {"segments": ["x" * size]} for size in (1048576, 1048577, 2097153)
    ]
    yield "diskcache-deque", deque_ops, [
        {"capacity": 1, "operations": [["append", "a"], ["append", "b"]]},
        {"capacity": 5, "operations": []},
    ]
    yield "dns-wire-name", lambda p: list(dns.name.from_text(p["name"]).to_wire()), [
        {"name": "."},
        {"name": "a"},
        {"name": "_http._tcp.example"},
    ]
    yield "webencodings-label", encoding_name, [
        {"label": "utf-16"},
        {"label": "UTF-8"},
        {"label": "\tShift_JIS\n"},
        {"label": "not-an-encoding"},
    ] + [{"label": key} for key in sorted(webencodings.labels.LABELS)]
    yield "xlrd-serial-date", lambda p: xldate_as_datetime(
        p["serial"], p["datemode"]
    ).isoformat(timespec="milliseconds"), [
        {"serial": 0, "datemode": 0},
        {"serial": 0, "datemode": 1},
        {"serial": 1, "datemode": 0},
        {"serial": 1, "datemode": 1},
        {"serial": 59, "datemode": 0},
        {"serial": 59, "datemode": 1},
        {"serial": 60, "datemode": 0},
        {"serial": 60, "datemode": 1},
        {"serial": 61.125, "datemode": 0},
        {"serial": 61.125, "datemode": 1},
        {"serial": 44000.123, "datemode": 0},
        {"serial": 44000.123, "datemode": 1},
    ]
    yield "xlwt-cell-address", lambda p: rowcol_to_cell(
        p["row"], p["column"], p["row_abs"], p["col_abs"]
    ), [
        {"row": 65535, "column": 0, "row_abs": False, "col_abs": True},
        {"row": 65535, "column": 25, "row_abs": False, "col_abs": True},
        {"row": 65535, "column": 26, "row_abs": False, "col_abs": True},
        {"row": 65535, "column": 255, "row_abs": False, "col_abs": True},
    ] + [
        {"row": 0, "column": col, "row_abs": False, "col_abs": False}
        for col in range(256)
    ]
    yield "odfpy-paragraph-text", odf_text, [
        {"runs": []},
        {"runs": [{"spaces": 1}, {"text": "山"}]},
    ]
    yield "cbor2-canonical-bytes", lambda p: list(
        cbor2.dumps(p["value"], canonical=True)
    ), [
        {"value": "猫"},
        {"value": [23, 24, 255, 256, 65536, 4294967296, -1, False]},
        {"value": {"bbb": 1, "a": 2, "zz": 3}},
    ]
    yield "bencodepy-encode", lambda p: list(
        bencodepy.encode(sorted_tree(p["value"]))
    ), [{"value": []}, {"value": {"z": "", "a": 123}}, {"value": -3}]
    yield "construct-prefixed-strings", lambda p: list(
        PrefixedArray(VarInt, PascalString(VarInt, "utf8")).build(p["strings"])
    ), [
        {"strings": []},
        {
            "strings": [
                "",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ]
        },
    ]
    yield "pyasn1-der-oid", lambda p: list(der_encode(ObjectIdentifier(p["arcs"]))), [
        {"arcs": [0, 0]},
        {"arcs": [2, 999, 128]},
        {"arcs": [1, 3] + [1] * 128},
    ]
    yield "crccheck-checksum", lambda p: CRC[p["algorithm"]].calc(bytes(p["data"])), [
        {"algorithm": "modbus", "data": []},
        {"algorithm": "modbus", "data": [0, 255, 17]},
        {"algorithm": "xmodem", "data": []},
        {"algorithm": "xmodem", "data": [0, 255, 17]},
        {"algorithm": "crc32", "data": []},
        {"algorithm": "crc32", "data": [0, 255, 17]},
    ]
    yield "imagesize-header-dimensions", lambda p: imagesize.get(
        io.BytesIO(bytes(p["data"]))
    ), [
        {
            "data": list(
                bytes.fromhex(
                    "89 50 4e 47 0d 0a 1a 0a 00 00 00 0d 49 48 44 52 00 00 01 00 00 00 00 10 00 00 00 00 00 00 00 00 00 00"
                )
            )
        }
    ]
    yield "piexif-user-comment", lambda p: list(
        UserComment.dump(p["text"], encoding=p["encoding"])
    ), [
        {"text": "", "encoding": "ascii"},
        {"text": "ab!", "encoding": "ascii"},
        {"text": "雪😀", "encoding": "ascii"},
    ]
    yield "docstring-google-args", doc_params, [
        {"text": "A summary."},
        {"text": "Sum.\n\nArgs:\n  n (int): Number."},
    ]
    yield "pystache-interpolate", lambda p: pystache.render(
        p["template"], p["values"]
    ), [
        {"template": "{{x}}{{missing}}", "values": {"x": "\"'<>&"}},
        {"template": "plain", "values": {}},
    ]
    yield "slugify-ascii-words", lambda p: slugify(
        p["text"], stopwords=p["stopwords"], max_length=p["max_length"]
    ), [
        {"text": "--", "stopwords": [], "max_length": 0},
        {"text": "Blue Sky", "stopwords": [], "max_length": 5},
    ]
    yield "titlecase-words", lambda p: titlecase(p["text"]), [
        {"text": "the man in the moon"},
        {"text": "to be or not to"},
        {"text": ""},
    ]
    yield "pycountry-country-name", country_name, [
        {"code": "004"},
        {"code": "br"},
        {"code": "xxx"},
        {"code": ""},
    ] + [
        {"code": key}
        for c in pycountry.countries
        for key in (c.alpha_2, c.alpha_3, c.numeric)
    ]
    yield "emoji-english-name", lambda p: emoji.demojize(p["text"]) if emoji.is_emoji(
        p["text"]
    ) else None, [{"text": "🇯🇵"}, {"text": "👍🏻"}, {"text": "hello"}, {"text": "😺😺"}] + [
        {"text": key} for key in sorted(emoji.EMOJI_DATA)
    ]
    yield "rapidfuzz-indel-distance", lambda p: Indel.distance(p["left"], p["right"]), [
        {"left": "a", "right": "b"},
        {"left": "雪日", "right": "白雪"},
        {"left": "", "right": "abc"},
    ]
    yield "langcodes-standard-tag", lambda p: langcodes.standardize_tag(p["tag"]), [
        {"tag": "iw-IL"},
        {"tag": "sh"},
        {"tag": "zh-Hant-tw"},
        {"tag": "pt-br"},
    ] + [
        {"tag": k + "-" + v}
        for k, v in langcodes.data_dicts.DEFAULT_SCRIPTS.items()
        if len(k) == 2
    ] + [
        {"tag": "fr-" + key}
        for key in langcodes.data_dicts.TERRITORY_REPLACEMENTS
        if len(key) == 2 or key.isdigit()
    ]
    yield "mistletoe-heading-levels", lambda p: [
        node.level for node in mistletoe.Document(p["source"]).children
    ], [{"source": ""}, {"source": "###### End\n##"}]
    yield "pysubs2-srt-time", lambda p: SubripFormat.ms_to_timestamp(
        p["milliseconds"]
    ), [{"milliseconds": 0}, {"milliseconds": 359999999}]
    yield "jax-log-softmax", lambda p: jax.nn.log_softmax(
        jnp.asarray(p["logits"], dtype=jnp.float64)
    ).tolist(), [{"logits": [-1000, -1001]}, {"logits": [4]}]
    yield "optax-adam-updates", adam, [
        {"gradients": [], "learning_rate": 1},
        {"gradients": [0, 0.2, -0.2], "learning_rate": 0.25},
    ]
    yield "autograd-polynomial-gradient", poly_grad, [
        {"coefficients": [7], "points": [1]},
        {"coefficients": [0, 0.5], "points": [-2, 2]},
    ]
    yield "hmmlearn-log-likelihood", hmm_score, [
        {
            "start": [1],
            "transition": [[1]],
            "emission": [[0.4, 0.6]],
            "observations": [1, 0, 1],
        }
    ]
    yield "tsfresh-series-features", features, [
        {"values": [4], "threshold": 4},
        {"values": [2, 2], "threshold": 2},
    ]
    yield "ruptures-l2-cost", lambda p: float(
        CostL2().fit(np.asarray(p["signal"])).error(p["start"], p["end"])
    ), [
        {"signal": [[1], [3], [5]], "start": 1, "end": 3},
        {"signal": [[2, 1]], "start": 0, "end": 1},
    ]
    yield "posthocs-significance-table", lambda p: sign_table(
        np.asarray(p["matrix"], dtype=float), lower=p["lower"], upper=p["upper"]
    ).values.tolist(), [
        {"matrix": [[1, 0], [0.01, 1]], "lower": False, "upper": True},
        {"matrix": [[1, 0.049], [0.049, 1]], "lower": True, "upper": False},
    ]
    yield "properscoring-ensemble-crps", lambda p: float(
        crps_ensemble(p["observation"], p["forecasts"])
    ), [
        {"observation": 4, "forecasts": [4]},
        {"observation": 0, "forecasts": [-1, -1, 2]},
    ]
    yield "pyod-mad-scores", lambda p: MAD().fit(
        np.asarray(p["values"]).reshape(-1, 1)
    ).decision_scores_.tolist(), [
        {"values": [2, 2, 2]},
        {"values": [0, 0, 1]},
        {"values": [1, 2, 3, 4]},
    ]
    yield "mlxtend-frequent-itemsets", itemsets, [
        {
            "transactions": [["a", "b"], ["b", "a", "a"]],
            "min_support": 1,
            "max_size": 2,
        },
        {"transactions": [[]], "min_support": 0.1, "max_size": 1},
    ]
    yield "pytransform3d-axis-angle", lambda p: matrix_from_axis_angle(
        [*p["axis"], p["angle"]]
    ).ravel().tolist(), [
        {"axis": [0, 0, 0], "angle": 2},
        {"axis": [1, 2, 3], "angle": -0.5},
    ]
    yield "geographiclib-spherical-distance", lambda p: Geodesic(
        p["radius"], 0
    ).Inverse(*p["first"], *p["second"])["s12"], [
        {"first": [35, 140], "second": [35, 140], "radius": 6371000},
        {"first": [-20, 0], "second": [20, 180], "radius": 1},
    ]
    yield "utm-zone", lambda p: (
        utm.latlon_to_zone_number(p["latitude"], p["longitude"]),
        utm.latitude_to_zone_letter(p["latitude"]),
    ), [
        {"latitude": 60, "longitude": 3},
        {"latitude": -80, "longitude": 180},
        {"latitude": 84, "longitude": 42},
    ] + [
        {"latitude": lat, "longitude": lon}
        for lat in (-80, 0, 56, 64, 72, 84)
        for lon in (-180, 0, 3, 9, 12, 21, 33, 42, 180)
    ]
    yield "rasterio-bounds-window", raster_window, [
        {"origin": [0, 0], "pixel": [3, 4], "bounds": [-2, -2, 2, 2]}
    ]
    yield "colormath-delta-e", lambda p: delta_e_cie1976(
        np.array(p["reference"]), np.asarray(p["samples"]).reshape(-1, 3)
    ).tolist(), [
        {"reference": [0, 0, 0], "samples": []},
        {"reference": [0, 0, 0], "samples": [[1, -1, 1]]},
    ]
    yield "branca-color-ramp", color_ramp, [
        {
            "stops": [-1, 0, 2],
            "colors": [[0, 0, 0, 0], [10, 255, 22, 255], [75, 55, 33, 255]],
            "values": [-10, 0, 1, 2, 3],
        }
    ]
    yield "svgwrite-polyline", lambda p: Polyline(points=p["points"]).tostring(), [
        {"points": [[2, 3]]},
        {"points": [[-1, -1], [0, 0]]},
    ]
    yield "midiutil-tuning-bytes", lambda p: frequencyTransform(p["frequency"]), [
        {"frequency": 440},
        {"frequency": 261.626},
        {"frequency": 880},
    ]
    yield "soundfile-pcm16-bytes", pcm_bytes, [
        {"frames": [[1], [-1]]},
        {"frames": [[7, 8, 9]]},
    ]
    yield "pytweening-easing", lambda p: [
        getattr(pytweening, p["curve"])(t) for t in p["times"]
    ], [
        {"curve": "linear", "times": [0, 0.25, 1]},
        {"curve": "easeInQuad", "times": [0, 0.25, 1]},
        {"curve": "easeOutCubic", "times": [0, 0.25, 1]},
    ]


BOUNDARIES = {
    "svgwrite-polyline": [{"points": []}],
    "virtualenv-interpreter-spec": [{"spec": "py3x"}],
    "entrypoint-components": [{"value": ":x"}],
    "semver-bump": [{"version": "1.2", "part": "patch"}],
    "flake8-file-codes": [{"text": "a.py F1"}],
    "iniconfig-sections": [{"text": "x=2"}, {"text": "[x]\na=1\na=2"}],
    "dictdiffer-map-operations": [{"before": {"x.y": "1"}, "after": {}}],
    "dpath-search": [{"document": {}, "pattern": "**"}],
    "voluptuous-clamp": [{"values": [], "minimum": 2, "maximum": 1}],
    "cattrs-typed-pairs": [{"pairs": [["no", 1]]}],
    "httpcore-url-parts": [{"url": "mailto:x"}],
    "webob-content-range": [{"range": "other", "length": 3}],
    "limits-rate-spec": [{"limits": "3/yearly"}],
    "backoff-exponential": [{"base": 0, "factor": 1, "count": 2}],
    "diskcache-deque": [{"capacity": 0, "operations": []}],
    "dns-wire-name": [
        {"name": "x..y"},
        {"name": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
    ],
    "xlrd-serial-date": [{"serial": -1, "datemode": 0}],
    "xlwt-cell-address": [
        {"row": 0, "column": 256, "row_abs": False, "col_abs": False}
    ],
    "odfpy-paragraph-text": [{"runs": [{"spaces": 1000001}]}],
    "cbor2-canonical-bytes": [{"value": 1.25}],
    "bencodepy-encode": [{"value": None}],
    "pyasn1-der-oid": [{"arcs": [1, 40]}],
    "crccheck-checksum": [{"algorithm": "other", "data": []}],
    "imagesize-header-dimensions": [{"data": [71, 73]}],
    "piexif-user-comment": [{"text": "abc", "encoding": "unknown"}],
    "docstring-google-args": [{"text": "hi\n\nReturns:\n  a"}],
    "pystache-interpolate": [{"template": "{{#x}}", "values": {}}],
    "slugify-ascii-words": [{"text": "猫", "stopwords": [], "max_length": 0}],
    "titlecase-words": [{"text": "LOUD"}],
    "langcodes-standard-tag": [{"tag": "en-u-co-phonebk"}],
    "mistletoe-heading-levels": [{"source": "plain paragraph"}],
    "pysubs2-srt-time": [{"milliseconds": 360000000}],
    "jax-log-softmax": [{"logits": []}],
    "optax-adam-updates": [{"gradients": [1e300], "learning_rate": 1}],
    "autograd-polynomial-gradient": [{"coefficients": [], "points": [1]}],
    "hmmlearn-log-likelihood": [
        {"start": [1], "transition": [[1]], "emission": [[1, 0]], "observations": [1]}
    ],
    "tsfresh-series-features": [{"values": [], "threshold": 0}],
    "ruptures-l2-cost": [{"signal": [[0]], "start": 1, "end": 1}],
    "posthocs-significance-table": [{"matrix": [[1]], "lower": False, "upper": False}],
    "properscoring-ensemble-crps": [{"observation": 0, "forecasts": []}],
    "pyod-mad-scores": [{"values": []}],
    "mlxtend-frequent-itemsets": [
        {"transactions": [], "min_support": 0.5, "max_size": 2}
    ],
    "geographiclib-spherical-distance": [
        {"first": [91, 0], "second": [0, 1], "radius": 1}
    ],
    "utm-zone": [{"latitude": 85, "longitude": 1}],
    "rasterio-bounds-window": [
        {"origin": [0, 0], "pixel": [0, 1], "bounds": [0, 0, 1, 1]}
    ],
    "branca-color-ramp": [
        {"stops": [0, 0], "colors": [[0, 0, 0, 0], [0, 0, 0, 0]], "values": [0]}
    ],
    "midiutil-tuning-bytes": [{"frequency": 0}],
    "soundfile-pcm16-bytes": [{"frames": [[1], [1, 2]]}],
    "pytweening-easing": [{"curve": "linear", "times": [2]}],
}

if __name__ == "__main__":
    run_comparisons(cases, BOUNDARIES, "requirements-expansion.txt", __doc__, 60)
