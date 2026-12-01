"""Compare 60 practical Rust endpoints with their published Python libraries."""
from io import BytesIO
import gzip
from datetime import timedelta
from decimal import Decimal
from pathlib import Path
from tempfile import TemporaryDirectory

from asttokens import LineNumbers
from parso.utils import split_lines
import jedi
import mccabe
import pycodestyle
from box import Box
import toml
from configobj import ConfigObj
from dicttoxml import dicttoxml
import jsonref
from waitress.utilities import build_http_date
from gunicorn.util import parse_address
from uvicorn.protocols.utils import get_path_with_query_string
from webargs import fields as wf
from marshmallow import fields as mf
from apispec import APISpec
from flask import Flask
from flask_cors.core import get_cors_options, get_cors_origins
from dominate import tags
import cssutils
import csscompressor
from engineio.packet import Packet, MESSAGE
import png
from olefile.olefile import filetime2datetime
from rarfile import parse_dos_time
from pdfminer.utils import apply_matrix_pt
from pdfplumber.utils.geometry import get_bbox_overlap
from fpdf.util import get_scale_factor
from pythonosc.osc_message_builder import OscMessageBuilder
import m3u8
import srt
from can.util import len2dlc, dlc2len
import portion as P
from intervaltree import IntervalTree
from sortedcollections import ValueSortedDict
from heapdict import heapdict
from datasketch import MinHash
import numpy as np
import bitmath
from netaddr import IPNetwork, cidr_merge
import phonenumbers
import roman
import base45
from wordfreq import zipf_to_freq, freq_to_zipf
import wordninja
import pygtrie
from flashtext import KeywordProcessor
import jaconv
from pypinyin.contrib.tone_convert import tone3_to_tone
from pylatexenc.latex2text import LatexNodes2Text
from uniseg.graphemecluster import grapheme_clusters
import pyphen
from sacremoses import MosesPunctNormalizer
import numpy_financial as npf
from moneyed import Money
from business_calendar import Calendar
from haversine import haversine
from transforms3d.euler import euler2quat
from simple_pid import PID
from transitions import Machine
import pydot
from constraint import Problem, AllDifferentConstraint
import control
from library_comparisons import run_comparisons


def complexity(p):
    graph = mccabe.PathGraph("function", "function", 1, 0)
    nodes = {n: mccabe.PathNode(n) for edge in p["edges"] for n in edge}
    for a, b in p["edges"]:
        graph.connect(nodes[a], nodes[b])
    return graph.complexity()


def box_value(p):
    return Box(p["document"], box_dots=True)[p["path"]]


def local_alias(p):
    return jsonref.replace_refs({"definitions": p["definitions"]}, proxies=False)[
        "definitions"
    ][p["key"]]


def api_document(p):
    spec = APISpec(title=p["title"], version=p["version"], openapi_version="3.0.3")
    for path, method, summary, response in p["operations"]:
        spec.path(
            path=path,
            operations={
                method: {
                    "summary": summary,
                    "responses": {"200": {"description": response}},
                }
            },
        )
    return spec.to_dict()


def html_tag(p):
    return getattr(tags, p["tag"])(p["text"], **dict(p["attrs"])).render()


def css_color(p):
    v = cssutils.css.ColorValue(p["color"])
    return list(map(float, (v.red, v.green, v.blue, v.alpha)))


def gray_png(rows, interlace=False):
    buffer = BytesIO()
    png.Writer(
        len(rows[0]), len(rows), greyscale=True, bitdepth=8, interlace=interlace
    ).write(buffer, rows)
    return {"data": list(buffer.getvalue())}


def osc_message(p):
    builder = OscMessageBuilder(address=p["address"])
    for v in p["values"]:
        builder.add_arg(v, "i")
    return list(builder.build().dgram)


def subtitle_file(p):
    cues = [
        srt.Subtitle(
            index=i,
            start=timedelta(milliseconds=a),
            end=timedelta(milliseconds=b),
            content=s,
        )
        for i, a, b, s in p["cues"]
    ]
    return srt.compose(cues, reindex=False)


def interval_union(p):
    result = P.empty()
    for a, b in p["intervals"]:
        result |= P.closedopen(a, b)
    return [(i.lower, i.upper) for i in result]


def value_order(p):
    data = ValueSortedDict()
    for k, v in p["items"]:
        data[k] = v
    return list(data.items())


def drain_heap(p):
    data = heapdict()
    for k, v in p["updates"]:
        data[k] = v
    return [data.popitem() for _ in range(len(data))]


def signature_similarity(p):
    a, b = [
        MinHash(scheme="legacy", hashvalues=np.asarray(p[k], dtype=np.uint64))
        for k in ("left", "right")
    ]
    return float(a.jaccard(b))


def phone(p):
    s = p["national"]
    zeros = min(len(s) - 1, len(s) - len(s.lstrip("0")))
    n = phonenumbers.PhoneNumber(country_code=p["country"], national_number=int(s))
    if zeros:
        n.italian_leading_zero = True
        n.number_of_leading_zeros = zeros
    return phonenumbers.format_number(n, phonenumbers.PhoneNumberFormat.E164)


def segment_words(p):
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "words.gz"
        with gzip.open(path, "wt", encoding="utf8") as f:
            f.write("\n".join(p["vocabulary"]))
        return wordninja.LanguageModel(path).split(p["text"])


def longest_prefix(p):
    match = pygtrie.CharTrie(p["entries"]).longest_prefix(p["text"])
    return tuple(match) if match else None


def keyword_spans(p):
    processor = KeywordProcessor()
    for k, v in p["keywords"].items():
        processor.add_keyword(k, v)
    return processor.extract_keywords(p["text"], span_info=True)


def hyphens(p):
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "patterns.dic"
        path.write_text("UTF-8\n" + "\n".join(p["patterns"]) + "\n", encoding="utf8")
        return list(
            pyphen.Pyphen(
                filename=path, cache=False, left=p["left"], right=p["right"]
            ).positions(p["word"])
        )


def business_offset(p):
    return (
        Calendar(holidays=p["holidays"])
        .addbusdays(p["date"], p["offset"])
        .strftime("%Y-%m-%d")
    )


def pid_outputs(p):
    pid = PID(
        *p["gains"],
        setpoint=p["setpoint"],
        output_limits=tuple(p["limits"]),
        sample_time=None,
    )
    return [pid(value, dt=dt) for value, dt in p["samples"]]


def state_trace(p):
    machine = Machine(
        states=p["states"],
        initial=p["initial"],
        transitions=p["rules"],
        auto_transitions=False,
    )
    trace = [machine.state]
    for event in p["events"]:
        machine.trigger(event)
        trace.append(machine.state)
    return trace


def dot_graph(p):
    graph = pydot.Dot(p["name"], graph_type="digraph")
    for a, b in p["edges"]:
        graph.add_edge(pydot.Edge(a, b))
    return graph.to_string()


def distinct_assignments(p):
    problem = Problem()
    for i, domain in enumerate(p["domains"]):
        problem.addVariable(i, sorted(set(domain)))
    problem.addConstraint(AllDifferentConstraint())
    return sorted(
        [s[i] for i in range(len(p["domains"]))] for s in problem.getSolutions()
    )


def transfer_response(p):
    value = control.evalfr(
        control.tf(p["numerator"], p["denominator"]), complex(*p["point"])
    )
    return [float(value.real), float(value.imag)]


def cases():
    yield "asttokens-source-positions", lambda p: [
        LineNumbers(p["source"]).offset_to_line(n) for n in p["offsets"]
    ], [
        {"source": "", "offsets": [-3, 0, 4]},
        {"source": "A\rB", "offsets": [0, 1, 2, 3]},
    ]
    yield "parso-source-lines", lambda p: split_lines(
        p["source"], keepends=p["keepends"]
    ), [
        {"source": "", "keepends": False},
        {"source": "A\rB", "keepends": True},
        {"source": "abc\r\n", "keepends": False},
    ]
    yield "jedi-module-names", lambda p: [
        (n.name, n.type, n.line, n.column) for n in jedi.Script(p["source"]).get_names()
    ], [{"source": "# skip\n\nvalue=-4"}, {"source": ""}]
    yield "mccabe-graph-complexity", complexity, [
        {"edges": []},
        {"edges": [["a", "a"]]},
        {"edges": [["a", "b"], ["a", "b"]]},
    ]
    yield "pycodestyle-indent-widths", lambda p: [
        pycodestyle.expand_indent(x) for x in p["lines"]
    ], [{"lines": ["猫", "\t\tz", "       \t"]}]
    yield "python-box-dotted-value", box_value, [
        {"document": {"v": None}, "path": "v"},
        {"document": {"a": {"b": [1, 2]}}, "path": "a.b"},
    ]
    yield "toml-scalar-table", lambda p: toml.dumps(dict(p["items"])), [
        {"items": []},
        {"items": [["n", -3], ["empty", []]]},
    ]
    yield "configobj-template-values", lambda p: ConfigObj(
        {"section": p["values"]}, interpolation="template"
    )["section"][p["key"]], [
        {"values": {"a": "hi"}, "key": "a"},
        {"values": {"x": "a", "y": "$x$x"}, "key": "y"},
    ]
    yield "dicttoxml-record-xml", lambda p: dicttoxml(
        dict(p["items"]), attr_type=False, custom_root="record", return_bytes=False
    ), [{"items": []}, {"items": [["v", "<\"'>"]]}]
    yield "jsonref-local-alias", local_alias, [
        {"definitions": {"a": 7}, "key": "a"},
        {"definitions": {"x": {"$ref": "#/definitions/y"}, "y": None}, "key": "x"},
    ]
    yield "waitress-http-date", lambda p: build_http_date(p["seconds"]), [
        {"seconds": 0},
        {"seconds": 951827696},
        {"seconds": 253402300799},
    ]
    yield "gunicorn-bind-address", lambda p: parse_address(
        p["address"], default_port=p["default_port"]
    ), [
        {"address": "Example.ORG", "default_port": 80},
        {"address": "", "default_port": 9000},
        {"address": ":0", "default_port": 80},
    ]
    yield "uvicorn-request-target", lambda p: get_path_with_query_string(
        {"raw_path": bytes(p["raw_path"]), "query_string": p["query"].encode("ascii")}
    ), [{"raw_path": [47, 255, 34], "query": ""}, {"raw_path": [47], "query": "a=%20"}]
    yield "webargs-delimited-ints", lambda p: wf.DelimitedList(
        mf.Integer(), delimiter=p["delimiter"]
    ).deserialize(p["text"]), [
        {"text": "", "delimiter": ","},
        {"text": "+1::3", "delimiter": "::"},
    ]
    yield "apispec-operation-document", api_document, [
        {"title": "X", "version": "2", "operations": []},
        {
            "title": "X",
            "version": "2",
            "operations": [["/a", "post", "Add", "Added"], ["/a", "get", "Show", "OK"]],
        },
    ]
    yield "flask-cors-origin-match", lambda p: get_cors_origins(
        get_cors_options(
            Flask("reference"),
            {"origins": p["allowed"], "send_wildcard": p["send_wildcard"]},
        ),
        p["origin"],
    ), [
        {"allowed": ["*"], "origin": "http://a", "send_wildcard": True},
        {"allowed": ["https://a"], "origin": "https://b", "send_wildcard": False},
    ]
    yield "dominate-html-element", html_tag, [
        {"tag": "span", "attrs": [], "text": "雪"},
        {"tag": "a", "attrs": [["title", '<">']], "text": '"x"'},
    ]
    yield "cssutils-color-channels", css_color, [
        {"color": "#abc"},
        {"color": "transparent"},
        {"color": "rgb(255, 0, 1)"},
    ]
    yield "csscompressor-compact-lengths", lambda p: csscompressor.compress(
        p["selector"]
        + " { "
        + "".join(f"{k}: {v}px; " for k, v in p["declarations"])
        + "}"
    ), [
        {"selector": "p", "declarations": [["padding", 2]]},
        {"selector": "b", "declarations": []},
    ]
    yield "python-engineio-binary-packet", lambda p: Packet(
        MESSAGE, bytes(p["data"])
    ).encode(b64=True), [{"data": []}, {"data": [65, 66]}, {"data": [1, 2, 3]}]
    yield "pypng-gray-pixels", lambda p: [
        list(r) for r in png.Reader(bytes=bytes(p["data"])).read()[2]
    ], [gray_png([[97]]), gray_png([[0, 127, 255], [3, 2, 1]], interlace=True)]
    yield "olefile-filetime", lambda p: filetime2datetime(int(p["ticks"])).isoformat(
        timespec="microseconds"
    ), [{"ticks": "0"}, {"ticks": "19"}]
    yield "rarfile-dos-timestamp", lambda p: list(parse_dos_time(p["stamp"])), [
        {"stamp": 0},
        {"stamp": 4294967295},
    ]
    yield "pdfminer-six-page-transform", lambda p: list(
        apply_matrix_pt(p["matrix"], p["point"])
    ), [
        {"matrix": [1, 0, 0, 1, 0, 0], "point": [-2.5, 3]},
        {"matrix": [2, 0, 0, 3, -4, -5], "point": [1, 2]},
    ]
    yield "pdfplumber-box-overlap", lambda p: get_bbox_overlap(
        list(map(float, p["first"])), list(map(float, p["second"]))
    ), [
        {"first": [0, 0, 1, 2], "second": [1, 0, 2, 2]},
        {"first": [0, 0, 1, 1], "second": [1, 1, 2, 2]},
        {"first": [0, 0, 1, 1], "second": [2, 2, 3, 3]},
    ]
    yield "fpdf2-points", lambda p: [
        v * get_scale_factor(p["unit"]) for v in p["values"]
    ], [
        {"unit": "pt", "values": [-2, 1]},
        {"unit": "cm", "values": [-2, 1]},
        {"unit": "in", "values": [-2, 1]},
    ]
    yield "python-osc-int-message", osc_message, [
        {"address": "/a", "values": []},
        {"address": "/音", "values": [-2147483648, 2147483647]},
    ]
    yield "m3u8-media-segments", lambda p: [
        (float(s.duration), s.title, s.uri) for s in m3u8.loads(p["playlist"]).segments
    ], [
        {"playlist": "#EXTM3U\n"},
        {"playlist": "#EXTM3U\r\n#EXTINF:1.5,Snow\r\nsnow.ts\r\n"},
    ]
    yield "srt-subtitle-file", subtitle_file, [
        {"cues": []},
        {"cues": [[8, 0, 50, "雪"], [2, 500, 1200, "B"]]},
    ]
    yield "python-can-fd-lengths", lambda p: [
        (len2dlc(v), dlc2len(len2dlc(v))) for v in p["lengths"]
    ], [{"lengths": list(range(65))}]
    yield "portion-interval-union", interval_union, [
        {"intervals": []},
        {"intervals": [[2, 2], [3, 1], [-3, -1]]},
    ]
    yield "intervaltree-overlap-query", lambda p: sorted(
        (i.begin, i.end, i.data)
        for i in IntervalTree.from_tuples(p["intervals"]).overlap(*p["query"])
    ), [
        {"intervals": [[0, 2, "a"], [0, 2, "a"]], "query": [1, 2]},
        {"intervals": [[1, 3, "hi"]], "query": [2, 2]},
    ]
    yield "sortedcollections-value-order", value_order, [
        {"items": []},
        {"items": [["b", 2], ["a", 1], ["c", 2]]},
    ]
    yield "heapdict-priority-drain", drain_heap, [
        {"updates": []},
        {"updates": [["x", -1], ["y", 3]]},
    ]
    yield "datasketch-minhash-similarity", signature_similarity, [
        {"left": [1], "right": [1]},
        {"left": [1, 2], "right": [2, 1]},
    ]
    yield "bitmath-unit-conversion", lambda p: [
        getattr(getattr(bitmath, p["source"])(v), "to_" + p["target"])().value
        for v in p["values"]
    ], [
        {"source": "Bit", "target": "Byte", "values": [1, 8]},
        {"source": "GB", "target": "MiB", "values": [0, 2]},
    ]
    yield "netaddr-merge-cidrs", lambda p: list(
        map(str, cidr_merge([IPNetwork(n) for n in p["networks"]]))
    ), [
        {"networks": ["0.0.0.0/0"]},
        {"networks": []},
        {"networks": ["192.0.2.7/32", "192.0.2.8/32"]},
    ]
    yield "phonenumbers-e164", phone, [
        {"country": 81, "national": "312345678"},
        {"country": 1, "national": "000"},
    ]
    yield "roman-numerals", lambda p: roman.toRoman(p["number"]), [
        {"number": 0},
        {"number": 4999},
        {"number": 44},
    ] + [{"number": n} for n in range(0, 5000, 7)]
    yield "base45-encode", lambda p: base45.b45encode(bytes(p["data"])).decode(
        "ascii"
    ), [{"data": []}, {"data": [255, 255]}, {"data": [0]}] + [
        {"data": [n]} for n in range(256)
    ]
    yield "wordfreq-zipf-frequency", lambda p: [
        (zipf_to_freq if p["direction"] == "frequency" else freq_to_zipf)(x)
        for x in p["values"]
    ], [{"direction": "zipf", "values": [0.001, 1, 0.2]}]
    yield "wordninja-segment-words", segment_words, [
        {"vocabulary": ["a", "aa", "b"], "text": "aaaab"},
        {"vocabulary": ["a", "bb"], "text": "xyz"},
        {"vocabulary": ["a", "b"], "text": ""},
    ]
    yield "pygtrie-longest-prefix", longest_prefix, [
        {"entries": {"雪": "snow"}, "text": "雪国"},
        {"entries": {"a": "A"}, "text": "b"},
    ]
    yield "flashtext-keyword-spans", keyword_spans, [
        {"keywords": {"a": "A"}, "text": "_a a a1"},
        {"keywords": {}, "text": "tea"},
    ]
    yield "jaconv-katakana", lambda p: jaconv.hira2kata(
        p["text"], ignore=p["ignore"]
    ), [{"text": "ゕゖゝゞゟ雪😀", "ignore": ""}, {"text": "", "ignore": ""}] + [
        {"text": chr(n), "ignore": ""} for n in range(0x3040, 0x30A0)
    ]
    yield "pypinyin-tone-marks", lambda p: [tone3_to_tone(s) for s in p["syllables"]], [
        {"syllables": ["ma5", "lü4", "ou3", "er2", "ma"]}
    ] + [
        {"syllables": [s + str(n) for s in ("ma", "liu", "gui", "ao", "nv", "xue")]}
        for n in range(1, 6)
    ]
    yield "pylatexenc-greek-symbols", lambda p: [
        LatexNodes2Text().latex_to_text(chr(92) + n) for n in p["names"]
    ], [
        {
            "names": [
                "alpha",
                "beta",
                "gamma",
                "delta",
                "epsilon",
                "varepsilon",
                "zeta",
                "eta",
                "theta",
                "vartheta",
                "iota",
                "kappa",
                "lambda",
                "mu",
                "nu",
                "xi",
                "pi",
                "varpi",
                "rho",
                "varrho",
                "sigma",
                "varsigma",
                "tau",
                "upsilon",
                "phi",
                "varphi",
                "chi",
                "psi",
                "omega",
                "Gamma",
                "Delta",
                "Theta",
                "Lambda",
                "Xi",
                "Pi",
                "Sigma",
                "Upsilon",
                "Phi",
                "Psi",
                "Omega",
            ]
        }
    ]
    yield "uniseg-graphemes", lambda p: list(grapheme_clusters(p["text"])), [
        {"text": "\r\nx"},
        {"text": "각"},
        {"text": ""},
        {"text": "🇦🇧🇨"},
    ]
    yield "pyphen-pattern-hyphens", hyphens, [
        {"word": "abab", "patterns": ["a3b", "a2b"], "left": 1, "right": 1},
        {"word": "ABAB", "patterns": ["a1b", "ba2b"], "left": 1, "right": 1},
        {"word": "tea", "patterns": ["x1y"], "left": 2, "right": 2},
    ]
    yield "sacremoses-remove-controls", lambda p: MosesPunctNormalizer().remove_control_chars(
        p["text"]
    ), [
        {"text": "\ue000x\r\n"},
        {"text": "カフェ́"},
        {"text": ""},
    ]
    yield "numpy-financial-net-present-value", lambda p: float(
        npf.npv(p["rate"], p["flows"])
    ), [{"rate": 0, "flows": [-1, 3]}, {"rate": -0.1, "flows": [1, 2, 3]}]
    yield "py-moneyed-minor-units", lambda p: int(
        Money(Decimal(p["amount"]), p["currency"]).get_amount_in_sub_unit()
    ), [
        {"amount": "100.75", "currency": "JPY"},
        {"amount": ".0256", "currency": "KWD"},
        {"amount": "-.9", "currency": "JPY"},
        {"amount": "-92233720368547758.08", "currency": "USD"},
    ]
    yield "business-calendar-business-offset", business_offset, [
        {"date": "2024-03-03", "holidays": [], "offset": -1},
        {"date": "2024-03-02", "holidays": [], "offset": 0},
    ]
    yield "haversine-great-circle", lambda p: float(
        haversine(p["start"], p["end"], unit=p["unit"])
    ), [
        {"start": [35, 139], "end": [35, 139], "unit": "m"},
        {"start": [0, 179], "end": [0, -179], "unit": "mi"},
    ]
    yield "transforms3d-euler-quaternion", lambda p: euler2quat(
        *p["angles"]
    ).tolist(), [{"angles": [0, 0, 0]}, {"angles": [3.14, 0, -1]}]
    yield "simple-pid-controller-outputs", pid_outputs, [
        {
            "gains": [10, 2, 0],
            "setpoint": 2,
            "limits": [0, 3],
            "samples": [[0, 1], [2, 1], [5, 1]],
        }
    ]
    yield "transitions-state-trace", state_trace, [
        {"states": ["new"], "initial": "new", "rules": [], "events": []}
    ]
    yield "pydot-directed-graph", dot_graph, [
        {"name": "Empty", "edges": []},
        {"name": "Loop", "edges": [["a", "a"], ["a", "a"]]},
    ]
    yield "python-constraint-distinct-assignments", distinct_assignments, [
        {"domains": [[1], [1]]},
        {"domains": [[-1, 2, 3]]},
    ]
    yield "control-transfer-response", transfer_response, [
        {"numerator": [1, 2], "denominator": [1, 0, 3], "point": [2, -1]},
        {"numerator": [0], "denominator": [3], "point": [0, 0]},
    ]


BOUNDARIES = {
    "jedi-module-names": [{"source": "import math"}, {"source": "class = 1"}],
    "pycodestyle-indent-widths": [{"lines": ["a\nb"]}],
    "python-box-dotted-value": [{"document": {}, "path": "x"}],
    "toml-scalar-table": [{"items": [["x.y", 1]]}],
    "configobj-template-values": [{"values": {"a": "$a"}, "key": "a"}],
    "dicttoxml-record-xml": [{"items": [["0", "x"]]}],
    "jsonref-local-alias": [
        {"definitions": {"x": {"$ref": "#/definitions/x"}}, "key": "x"}
    ],
    "waitress-http-date": [{"seconds": -1}],
    "gunicorn-bind-address": [{"address": "host:x", "default_port": 80}],
    "uvicorn-request-target": [{"raw_path": [47], "query": "雪"}],
    "webargs-delimited-ints": [{"text": "1,,2", "delimiter": ","}],
    "apispec-operation-document": [
        {"title": "X", "version": "1", "operations": [["x", "get", "a", "b"]]}
    ],
    "flask-cors-origin-match": [
        {
            "allowed": ["https://*.org"],
            "origin": "https://a.org",
            "send_wildcard": False,
        }
    ],
    "dominate-html-element": [{"tag": "x y", "attrs": [], "text": ""}],
    "cssutils-color-channels": [{"color": "#GGG"}],
    "csscompressor-compact-lengths": [{"selector": "a,b", "declarations": []}],
    "pypng-gray-pixels": [{"data": [137, 80, 78, 71]}],
    "olefile-filetime": [{"ticks": "18446744073709551615"}],
    "pdfplumber-box-overlap": [{"first": [1, 2, 0, 1], "second": [0, 0, 1, 1]}],
    "fpdf2-points": [{"unit": "km", "values": [1]}],
    "python-osc-int-message": [{"address": "bad", "values": []}],
    "m3u8-media-segments": [{"playlist": "#EXTM3U\n#EXTINF:2,Missing"}],
    "srt-subtitle-file": [{"cues": [[1, 20, 1, "hi"]]}],
    "python-can-fd-lengths": [{"lengths": [65]}],
    "intervaltree-overlap-query": [{"intervals": [[1, 1, "bad"]], "query": [0, 2]}],
    "sortedcollections-value-order": [{"items": [["x", 1], ["x", 2]]}],
    "heapdict-priority-drain": [{"updates": [["x", 0], ["y", 0]]}],
    "datasketch-minhash-similarity": [{"left": [], "right": []}],
    "bitmath-unit-conversion": [{"source": "digits", "target": "Bit", "values": [1]}],
    "netaddr-merge-cidrs": [{"networks": ["1.2.3.4/33"]}],
    "phonenumbers-e164": [{"country": 0, "national": "234"}],
    "roman-numerals": [{"number": 5000}],
    "wordfreq-zipf-frequency": [{"direction": "zipf", "values": [0]}],
    "wordninja-segment-words": [{"vocabulary": [], "text": "abc"}],
    "pygtrie-longest-prefix": [{"entries": {"": "x"}, "text": "a"}],
    "flashtext-keyword-spans": [{"keywords": {"tea": "T"}, "text": "茶"}],
    "pypinyin-tone-marks": [{"syllables": ["xyz9"]}],
    "pylatexenc-greek-symbols": [{"names": ["unknown"]}],
    "pyphen-pattern-hyphens": [
        {"word": "tea", "patterns": ["12a"], "left": 1, "right": 1}
    ],
    "numpy-financial-net-present-value": [{"rate": -1, "flows": [1]}],
    "py-moneyed-minor-units": [{"amount": "3e5", "currency": "USD"}],
    "business-calendar-business-offset": [
        {"date": "2024-02-30", "holidays": [], "offset": 1}
    ],
    "haversine-great-circle": [{"start": [91, 0], "end": [0, 0], "unit": "km"}],
    "simple-pid-controller-outputs": [
        {"gains": [1, 0, 0], "setpoint": 0, "limits": [0, 1], "samples": [[0, 0]]}
    ],
    "transitions-state-trace": [
        {"states": ["idle"], "initial": "idle", "rules": [], "events": ["start"]}
    ],
    "pydot-directed-graph": [{"name": "bad name", "edges": []}],
    "python-constraint-distinct-assignments": [{"domains": [[]]}],
    "control-transfer-response": [
        {"numerator": [1], "denominator": [1, 0], "point": [0, 0]}
    ],
}

if __name__ == "__main__":
    run_comparisons(cases, BOUNDARIES, "requirements-practical.txt", __doc__, 60)
