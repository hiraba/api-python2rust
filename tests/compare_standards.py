"""Compare Rust ports of 60 developer, web, document, scientific and geographic APIs."""
import uuid
import awkward as ak
import bitstruct
from bitarray.util import int2ba
import bottleneck as bn
from charset_normalizer.utils import identify_sig_or_bom
from colorama import Back, Fore, Style
import colour
from colorspacious import cspace_convert
from cssselect import GenericTranslator
from distlib.scripts import enquote_executable
import feedparser
from filetype.types.image import Gif, Jpeg, Png
from furl import Query
import h3
from hashids import Hashids
from html5lib.serializer import HTMLSerializer
import html2text
from hyperlink import URL
import idna
import isbnlib
import jellyfish
import lmoments3
import markdown2
import morecantile
from morecantile import Tile
import mpmath as mp
import numpy as np
from parameterized import parameterized
from pathvalidate import sanitize_filename
from prettytable import PrettyTable
from publicsuffix2 import PublicSuffixList
import pyloudnorm as pyln
import pymannkendall as mk
import pymap3d
from pyproj import Transformer
from python_multipart.multipart import parse_options_header
from rfc3986.normalizers import normalize_percent_characters
from s2sphere import CellId
import shortuuid
import soupsieve
from sqids import Sqids
import sparse
from sse_starlette.sse import ServerSentEvent
from stdnum import luhn
import textstat
from texttable import Texttable
import textwrap3
from tinycss2.color3 import parse_color
from toposort import toposort
from typer.main import get_command_name
from ulid import ULID
import uritemplate
from wcmatch import fnmatch as wildmatch
from websocket import ABNF
import webvtt
from wsproto.frame_protocol import FrameProtocol
from xyzservices import TileProvider
from bibtexparser.customization import getnames
from library_comparisons import run_comparisons

tms = morecantile.tms.get("WebMercatorQuad")


def draw_table(p):
    table = Texttable(max_width=0)
    table.set_deco(0)
    table.set_cols_dtype(["t"] * len(p["rows"][0]))
    table.add_rows(p["rows"], header=False)
    return table.draw()


def csv_table(p):
    table = PrettyTable(p["headers"])
    table.add_rows(p["rows"])
    return table.get_csv_string()


def mime_options(p):
    media, options = parse_options_header(p["header"])
    return media.decode(), {k.decode(): v.decode() for k, v in options.items()}


def bom(p):
    encoding, signature = identify_sig_or_bom(bytes(p["data"]))
    return encoding, list(signature)


def html_markdown(p):
    converter = html2text.HTML2Text()
    converter.body_width = 0
    return converter.handle(p["html"])


def html_element(p):
    attrs = {(None, k): v for k, v in p["attributes"]}
    tokens = [
        dict(type="StartTag", name=p["tag"], namespace=None, data=attrs),
        dict(type="Characters", data=p["text"]),
        dict(type="EndTag", name=p["tag"], namespace=None),
    ]
    return HTMLSerializer(
        omit_optional_tags=False,
        quote_attr_values="always",
        quote_char='"',
        use_best_quote_char=False,
    ).render(tokens)


def fibonacci(p):
    with mp.workprec(p["index"] + 32):
        return str(int(mp.fib(p["index"])))


def trend_score(p):
    test = mk.original_test(p["series"])
    return [float(test.s), float(test.Tau)]


def moving(p):
    values = np.array(p["values"], dtype=float)
    means = bn.move_mean(values, window=p["window"], min_count=p["min_count"])
    return [None if np.isnan(v) else float(v) for v in means]


def coalesce(p):
    rows = np.asarray(p["entries"], dtype=np.int64).reshape(-1, 3)
    matrix = sparse.COO(rows[:, :2].T, rows[:, 2], shape=tuple(p["shape"]), prune=True)
    return np.column_stack([matrix.coords.T, matrix.data]).tolist()


def tile_url(p):
    provider = TileProvider(
        name="sample", url=p["template"], attribution="", subdomains=p["subdomains"]
    )
    return provider.build_url(x=p["x"], y=p["y"], z=p["z"], scale_factor=p["scale"])


def cases():
    import arviz as az
    import corner
    import dcor
    import pingouin as pg

    yield "typer-command-name", lambda p: get_command_name(p["name"]), [
        {"name": "_private_"},
        {"name": "already-kebab"},
        {"name": ""},
    ]
    yield "distlib-quote-executable", lambda p: enquote_executable(p["path"]), [
        {"path": "/usr/bin/env python"},
        {"path": "C:/Program Files/python"},
        {"path": '"/a b"'},
    ]
    yield "toposort-dependency-layers", lambda p: [
        sorted(layer) for layer in toposort({k: set(v) for k, v in p["graph"].items()})
    ], [{"graph": {}}, {"graph": {"a": ["a", "b", "b"], "z": []}}]
    yield "wcmatch-wildcard-select", lambda p: wildmatch.filter(
        p["names"], p["pattern"], flags=wildmatch.CASE | wildmatch.DOTMATCH
    ), [
        {"names": ["ab", "a", "a!"], "pattern": "a?"},
        {"names": ["", "a"], "pattern": ""},
    ]
    yield "pathvalidate-clean-posix-name", lambda p: str(
        sanitize_filename(p["name"], platform="linux")
    ), [
        {"name": "a\x01b\tc"},
        {"name": "ab\x00c"},
        {
            "name": "éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé"
        },
        {"name": "abc"},
    ]
    yield "textwrap3-wrap-words", lambda p: textwrap3.wrap(
        p["text"], width=p["width"]
    ), [
        {"text": "a abcdefgh", "width": 4},
        {"text": "", "width": 1},
        {"text": "abcdefgh", "width": 3},
        {"text": "a bbbbb", "width": 2},
        {"text": "ab cccc", "width": 2},
        {"text": "a longword c", "width": 4},
    ]
    yield "texttable-aligned-rows", draw_table, [
        {"rows": [["x"]]},
        {"rows": [["a", "bb"], ["xyz", "c"]]},
    ]
    yield "prettytable-csv-export", csv_table, [
        {"headers": ["x"], "rows": [[""], ["a\nb"]]},
        {"headers": ["a"], "rows": []},
    ]
    yield "parameterized-test-name", lambda p: parameterized.to_safe_name(p["value"]), [
        {"value": "__0__"},
        {"value": "++??"},
        {"value": ""},
    ]
    yield "colorama-ansi-style", lambda p: (
        Style.BRIGHT if p["bright"] else ""
    ) + getattr(Fore, p["foreground"].upper()) + getattr(
        Back, p["background"].upper()
    ) + p[
        "text"
    ] + Style.RESET_ALL, [
        {"text": "雪", "foreground": "yellow", "background": "blue", "bright": False}
    ]
    yield "idna-ascii-domain", lambda p: idna.encode(
        p["domain"], uts46=True, std3_rules=True
    ).decode(), [
        {"domain": "faß.de"},
        {"domain": "EXAMPLE.ORG"},
        {"domain": "bücher.example"},
    ]
    yield "wsproto-server-frame", lambda p: list(
        FrameProtocol(client=False, extensions=[]).send_data(bytes(p["data"]))
    ), [{"data": []}] + [{"data": [65] * n} for n in (125, 126, 65535, 65536)]
    yield "hyperlink-child-path", lambda p: URL.from_text(p["origin"]).child(
        *p["segments"]
    ).to_uri().to_text(), [
        {"origin": "http://x", "segments": ["a b", "x#?"]},
        {"origin": "http://x", "segments": [""]},
        {"origin": "http://x", "segments": ["a;b", "x=y"]},
    ]
    yield "furl-query-string", lambda p: Query(p["pairs"]).encode(), [
        {"pairs": []},
        {"pairs": [["", ""], ["x", "a/b+!"]]},
    ]
    yield "rfc3986-normalize-escapes", lambda p: normalize_percent_characters(
        p["value"]
    ), [{"value": "雪%x%2"}, {"value": "%ab%cd"}, {"value": ""}]
    yield "uritemplate-expand-query", lambda p: uritemplate.expand(
        p["template"], p["values"]
    ), [
        {"template": "a{?x,y}", "values": {"y": ""}},
        {"template": "/?q=0{&x}", "values": {"x": "+"}},
        {"template": "{?x}", "values": {}},
    ]
    yield "publicsuffix2-suffix-match", lambda p: PublicSuffixList(p["rules"]).get_tld(
        p["domain"]
    ), [
        {"rules": ["*.example"], "domain": "a.b.example"},
        {"rules": ["co.uk"], "domain": "WWW.CO.UK."},
        {"rules": [], "domain": "a.new"},
    ]
    yield "python-multipart-header-options", mime_options, [
        {"header": "Text/Plain; a=1; a=2"},
        {"header": "image/png"},
    ]
    yield "websocket-client-apply-mask", lambda p: list(
        ABNF.mask(bytes(p["key"]), bytes(p["data"]))
    ), [
        {"key": [0, 0, 0, 0], "data": []},
        {"key": [255, 17, 2, 3], "data": [0, 128, 255]},
    ]
    yield "sse-starlette-encode-event", lambda p: ServerSentEvent(
        **p
    ).encode().decode(), [
        {},
        {"comment": "a\r\nb", "data": "", "id": "a\nb", "retry": 100},
    ]
    yield "python-stdnum-luhn-digit", lambda p: luhn.calc_check_digit(p["digits"]), [
        {"digits": "0001"},
        {"digits": ""},
        {"digits": "9"},
    ]
    yield "isbnlib-isbn13", lambda p: isbnlib.to_isbn13(p["isbn"]), [
        {"isbn": "9780306406157"},
        {"isbn": "9780306406158"},
        {"isbn": "080442957X"},
        {"isbn": "0306406159"},
        {"isbn": ""},
    ]
    yield "python-ulid-encode-bytes", lambda p: str(
        ULID.from_bytes(bytes(p["data"]))
    ), [
        {
            "data": [
                255,
                255,
                255,
                255,
                255,
                255,
                255,
                255,
                255,
                255,
                255,
                255,
                255,
                255,
                255,
                255,
            ]
        },
        {"data": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]},
    ]
    yield "hashids-encode-integers", lambda p: Hashids().encode(*p["numbers"]), [
        {"numbers": []},
        {"numbers": [0]},
        {"numbers": [123456, 12]},
    ]
    yield "shortuuid-compact-uuid", lambda p: shortuuid.encode(uuid.UUID(p["uuid"])), [
        {"uuid": "00000000-0000-0000-0000-000000000000"},
        {"uuid": "ffffffff-ffff-ffff-ffff-ffffffffffff"},
    ]
    yield "sqids-sequence-id", lambda p: Sqids(blocklist=[]).encode(p["numbers"]), [
        {"numbers": [0]},
        {"numbers": []},
        {"numbers": [90000, 0, 3, 6]},
    ]
    yield "filetype-image-signature", lambda p: next(
        (d.mime for d in (Jpeg(), Png(), Gif()) if d.match(bytes(p["data"]))), None
    ), [{"data": []}, {"data": [71, 73, 70]}, {"data": [255, 216, 255]}]
    yield "charset-normalizer-byte-order-mark", bom, [
        {"data": [239, 187, 191]},
        {"data": [43, 47, 118, 57]},
        {"data": [254, 255]},
        {"data": []},
    ]
    yield "bitarray-integer-bits", lambda p: int2ba(
        int(p["value"]),
        length=p["length"],
        signed=p["signed"],
        endian="little" if p["little"] else "big",
    ).to01(), [
        {
            "value": "18446744073709551615",
            "length": 64,
            "signed": False,
            "little": False,
        },
        {"value": "0", "length": 1, "signed": False, "little": False},
    ]
    yield "bitstruct-pack-unsigned", lambda p: list(
        bitstruct.pack("".join("u" + str(w) for w in p["widths"]), *p["values"])
    ), [{"widths": [], "values": []}, {"widths": [1, 9], "values": [1, 256]}] + [
        {"widths": [i, j], "values": [(1 << i) - 1, 1]}
        for i in range(1, 12)
        for j in range(1, 9)
    ]
    yield "markdown2-atx-render", lambda p: str(markdown2.markdown(p["source"])), [
        {"source": "###### End"},
        {"source": "## A\n# B"},
    ]
    yield "html2text-paragraph-markdown", html_markdown, [
        {"html": "<p>A&amp;B<br/>C</p>"},
        {"html": "<p>日本語</p>"},
    ]
    yield "html5lib-serialize-element", html_element, [
        {"tag": "span", "attributes": [], "text": "雪"},
        {"tag": "div", "attributes": [["data-a", "<>"]], "text": "&>"},
    ]
    yield "tinycss2-hex-color", lambda p: list(parse_color(p["color"].strip())), [
        {"color": "#0011ff"},
        {"color": "transparent"},
    ] + [{"color": "#" + format(i, "03x")} for i in range(4096)]
    yield "cssselect-selector-xpath", lambda p: GenericTranslator().css_to_xpath(
        p["selector"]
    ), [{"selector": "*"}, {"selector": ".item"}, {"selector": "#x > p"}]
    yield "soupsieve-escape-identifier", lambda p: soupsieve.escape(p["value"]), [
        {"value": "-"},
        {"value": "-1a"},
        {"value": "\x00\t"},
        {"value": ""},
    ]
    yield "feedparser-rss-items", lambda p: [
        (e.get("title"), e.get("link"))
        for e in feedparser.parse(p["xml"].encode()).entries
    ], [
        {"xml": "<rss><channel><item><title>雪</title></item></channel></rss>"},
        {"xml": "<rss><channel/></rss>"},
    ]
    yield "bibtexparser-author-names", lambda p: getnames(p["names"]), [
        {"names": ["Euler", "", " Alan   Turing "]},
        {"names": []},
    ]
    yield "textstat-word-count", lambda p: textstat.lexicon_count(
        p["text"], removepunct=False
    ), [{"text": ""}, {"text": "茶\n水"}, {"text": "3.14 is one"}]
    yield "jellyfish-soundex-code", lambda p: jellyfish.soundex(p["name"]), [
        {"name": "Ashcraft"},
        {"name": "BHB"},
        {"name": "BAB"},
        {"name": "Pfister"},
        {"name": ""},
    ]
    yield "mpmath-fibonacci", fibonacci, [{"index": 0}, {"index": 1}, {"index": 1000}]
    yield "pymannkendall-trend-score", trend_score, [
        {"series": [2, 2, 2]},
        {"series": [4, 3, 2, 1]},
    ]
    yield "pingouin-cohen-d", lambda p: float(
        pg.compute_effsize(p["x"], p["y"], paired=False, eftype="cohen")
    ), [{"x": [1, 2], "y": [1, 2]}, {"x": [5, 5], "y": [1, 3]}]
    yield "arviz-credible-interval", lambda p: az.hdi(
        np.asarray(p["samples"], dtype=float), hdi_prob=p["probability"]
    ).tolist(), [
        {"samples": [3, 4, 5, 6], "probability": 0.5},
        {"samples": [5], "probability": 0.8},
    ]
    yield "corner-sample-quantiles", lambda p: list(
        corner.quantile(
            p["samples"], p["quantiles"], weights=np.asarray(p["weights"], dtype=float)
        )
    ), [{"samples": [3, 1, 2], "weights": [1, 1, 1], "quantiles": [0.25, 0.75]}]
    yield "lmoments3-sample-lmoments", lambda p: list(
        lmoments3.lmom_ratios(p["samples"], nmom=2)
    ), [{"samples": [1, 1]}, {"samples": [-2, 4]}]
    yield "bottleneck-moving-mean", moving, [
        {"values": [None, 2, None], "window": 2, "min_count": 2},
        {"values": [2], "window": 1, "min_count": 1},
    ]
    yield "awkward-flatten-lists", lambda p: ak.to_list(
        ak.flatten(ak.Array(p["rows"]), axis=1)
    ), [{"rows": [[], [3]]}, {"rows": [[None], [1]]}]
    yield "sparse-coalesce-coordinates", coalesce, [
        {"shape": [1, 1], "entries": []},
        {"shape": [1, 2], "entries": [[0, 1, 3], [0, 0, 2]]},
    ]
    yield "dcor-distance-covariance", lambda p: float(
        dcor.distance_covariance_sqr(
            np.asarray(p["x"], dtype=float),
            np.asarray(p["y"], dtype=float),
            method="naive",
        )
    ), [{"x": [2, 2], "y": [1, 3]}, {"x": [0], "y": [1]}]
    yield "pyproj-web-mercator", lambda p: list(
        Transformer.from_crs(4326, 3857, always_xy=True).transform(
            p["longitude"], p["latitude"]
        )
    ), [{"longitude": 0, "latitude": 0}, {"longitude": -180, "latitude": -75}]
    yield "xyzservices-tile-url", tile_url, [
        {
            "template": "https://tiles.example/{z}/{x}/{y}",
            "x": 0,
            "y": 0,
            "z": 0,
            "scale": "",
            "subdomains": ["a"],
        }
    ]
    yield "morecantile-quadkey", lambda p: tms.quadkey(Tile(p["x"], p["y"], p["z"])), [
        {"x": 0, "y": 0, "z": 1},
        {"x": 15, "y": 15, "z": 4},
    ] + [
        {"x": x, "y": y, "z": z}
        for z in range(1, 5)
        for x in range(1 << z)
        for y in range(1 << z)
    ]
    yield "h3-cell-parent", lambda p: h3.cell_to_parent(p["cell"], p["resolution"]), [
        {"cell": "8928308280fffff", "resolution": 9},
        {"cell": "8928308280fffff", "resolution": 0},
    ]
    yield "s2sphere-cell-token", lambda p: CellId.from_face_pos_level(
        p["face"], int(p["position"]), p["level"]
    ).to_token(), [
        {"face": 0, "position": "0", "level": 0},
        {"face": 5, "position": "2305843009213693951", "level": 30},
    ]
    yield "colorspacious-lab-xyz", lambda p: cspace_convert(
        p["lab"], "CIELab", "XYZ100"
    ).tolist(), [{"lab": [100, 0, 0]}, {"lab": [0, 0, 0]}, {"lab": [5, 2, -1]}]
    yield "colour-rgb-hsl", lambda p: list(colour.rgb2hsl(p["rgb"])), [
        {"rgb": [1, 0, 0]},
        {"rgb": [0.7, 0.7, 0.7]},
        {"rgb": [0, 0, 1]},
    ]
    yield "pyloudnorm-peak-normalize", lambda p: pyln.normalize.peak(
        np.asarray(p["samples"], dtype=float), p["target_db"]
    ).tolist(), [
        {"samples": [0.1], "target_db": 0},
        {"samples": [-1, 1], "target_db": -20},
    ]
    yield "webvtt-py-cue-text", lambda p: [
        (c.identifier, c.start, c.end, c.raw_text)
        for c in webvtt.from_string(p["source"])
    ], [
        {"source": "WEBVTT\n\n00:02:01.000 --> 00:02:02.123\n雪\n"},
        {"source": "WEBVTT\n"},
    ]
    yield "pymap3d-ecef-position", lambda p: list(
        pymap3d.geodetic2ecef(p["latitude"], p["longitude"], p["height"])
    ), [
        {"latitude": 35, "longitude": 139, "height": 10},
        {"latitude": -70, "longitude": 12, "height": 0},
    ]


BOUNDARIES = {
    "typer-command-name": [{"name": "山"}],
    "toposort-dependency-layers": [{"graph": {"a": ["b"], "b": ["a"]}}],
    "wcmatch-wildcard-select": [{"names": [], "pattern": "[x]"}],
    "pathvalidate-clean-posix-name": [{"name": "/root"}],
    "textwrap3-wrap-words": [{"text": "abc", "width": 0}],
    "texttable-aligned-rows": [{"rows": [["1"], ["2", "3"]]}],
    "prettytable-csv-export": [{"headers": ["x", "x"], "rows": []}],
    "colorama-ansi-style": [
        {"text": "x", "foreground": "pink", "background": "black", "bright": False}
    ],
    "idna-ascii-domain": [{"domain": "a..b"}, {"domain": "_demo.example"}],
    "hyperlink-child-path": [{"origin": "http://x/q", "segments": ["a"]}],
    "uritemplate-expand-query": [{"template": "{+path}", "values": {}}],
    "publicsuffix2-suffix-match": [{"rules": [], "domain": "a..b"}],
    "python-multipart-header-options": [{"header": 'text/html; a="broken'}],
    "websocket-client-apply-mask": [{"key": [0], "data": []}],
    "python-stdnum-luhn-digit": [{"digits": "12x"}],
    "python-ulid-encode-bytes": [{"data": [1]}],
    "shortuuid-compact-uuid": [{"uuid": "invalid"}],
    "bitarray-integer-bits": [
        {"value": "8", "length": 3, "signed": False, "little": False}
    ],
    "bitstruct-pack-unsigned": [{"widths": [2], "values": [4]}],
    "markdown2-atx-render": [{"source": "text"}],
    "html2text-paragraph-markdown": [{"html": "<div>hi</div>"}],
    "html5lib-serialize-element": [{"tag": "br", "attributes": [], "text": ""}],
    "tinycss2-hex-color": [{"color": "#xyz"}],
    "cssselect-selector-xpath": [{"selector": "div + p"}],
    "feedparser-rss-items": [{"xml": "<feed/>"}],
    "bibtexparser-author-names": [{"names": ["{Research Team}"]}],
    "jellyfish-soundex-code": [{"name": "123"}],
    "mpmath-fibonacci": [{"index": 10001}],
    "pymannkendall-trend-score": [{"series": [1]}],
    "pingouin-cohen-d": [{"x": [1, 1], "y": [2, 2]}],
    "arviz-credible-interval": [{"samples": [1], "probability": 1.1}],
    "corner-sample-quantiles": [
        {"samples": [1, 2], "weights": [0, 1], "quantiles": [0.5]}
    ],
    "lmoments3-sample-lmoments": [{"samples": []}],
    "bottleneck-moving-mean": [{"values": [1], "window": 3, "min_count": 1}],
    "sparse-coalesce-coordinates": [{"shape": [1, 1], "entries": [[1, 0, 2]]}],
    "dcor-distance-covariance": [{"x": [0], "y": []}],
    "pyproj-web-mercator": [{"longitude": 0, "latitude": 90}],
    "xyzservices-tile-url": [
        {"template": "{token}", "x": 0, "y": 0, "z": 0, "scale": "", "subdomains": []}
    ],
    "morecantile-quadkey": [{"x": 8, "y": 0, "z": 3}],
    "h3-cell-parent": [
        {"cell": "1234", "resolution": 0},
        {"cell": "8928308280fffff", "resolution": 10},
    ],
    "s2sphere-cell-token": [{"face": 6, "position": "0", "level": 0}],
    "colour-rgb-hsl": [{"rgb": [2, 0, 0]}],
    "pyloudnorm-peak-normalize": [{"samples": [0, 0], "target_db": -3}],
    "webvtt-py-cue-text": [{"source": "WEBVTT\n\ninvalid cue"}],
    "pymap3d-ecef-position": [{"latitude": 91, "longitude": 0, "height": 0}],
}

if __name__ == "__main__":
    run_comparisons(cases, BOUNDARIES, "requirements-standards.txt", __doc__, 60)
