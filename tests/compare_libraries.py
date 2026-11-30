"""Differential tests for the Rust library ports and their HTTP adapters (Python 3.12)."""
import argparse
from io import BytesIO
import json
import math
from pathlib import Path
import random
from tempfile import TemporaryDirectory
import os
from importlib.metadata import version

from http_helpers import fetch, server


def samples(rng):
    import numpy as np
    import pandas as pd
    from scipy.spatial import distance
    from sklearn.metrics import confusion_matrix
    import networkx as nx
    from sympy import divisors
    from matplotlib import colors
    from nltk.util import ngrams
    from bs4 import BeautifulSoup

    def counts(d):
        return np.bincount(
            np.array(d["x"], dtype=np.int64),
            weights=d.get("weights"),
            minlength=d.get("minlength", 0),
        ).tolist()

    yield "numpy-bincount", "/bincount", counts, [
        {"x": []},
        {"x": [], "minlength": 4, "weights": [1]},
        {"x": [2, 2, 0, 5]},
        {"x": [1, 0, 1], "weights": [0.5, 2, -0.25], "minlength": 5},
        {"x": [rng.randrange(24) for _ in range(100)]},
        {"x": [1, 2], "weights": [0]},
        {"x": [-1]},
    ]

    def factor(d):
        codes, uniques = pd.factorize(
            np.array(d["values"], dtype=object),
            sort=d.get("sort", False),
            use_na_sentinel=d.get("use_na_sentinel", True),
        )
        return {"codes": codes.tolist(), "uniques": [None if pd.isna(s) else s for s in uniques]}

    yield "pandas-factorize", "/factorize", factor, [
        {"values": v, "sort": sort, "use_na_sentinel": sentinel}
        for v in ([], [None, None], ["", "猫", None, "é", "猫", "e\u0301"])
        for sort in (True, False)
        for sentinel in (True, False)
    ]

    def dist(d):
        return float(getattr(distance, d["metric"])(d["u"], d["v"], w=d.get("w")))

    yield "scipy-distance", "/distance", dist, [
        {"metric": metric, **case}
        for metric in ("cityblock", "euclidean")
        for case in (
            {"u": [0, 0], "v": [3, 4]},
            {"u": [1, 2, 3], "v": [0, 2, 4], "w": [0.25, 0, 9]},
            {"u": [], "v": []},
            {"u": [1, -3], "v": [1, -3]},
            {"u": [0], "v": [1], "w": [-1]},
            {"u": [rng.uniform(-10, 10) for _ in range(30)], "v": [0] * 30},
        )
    ]

    def matrix(d):
        return confusion_matrix(**d).tolist()

    yield "sklearn-confusion", "/confusion-matrix", matrix, [
        {"y_true": [2, 1, 1, 0, 0], "y_pred": [0, 1, 2, 0, 1], "labels": label, "normalize": mode}
        for label in (None, [2, 1, 0, 3], [2, 0])
        for mode in (None, "true", "pred", "all")
    ] + [
        {"y_true": [], "y_pred": []},
        {"y_true": [0], "y_pred": [0, 1]},
        {"y_true": [1], "y_pred": [2], "labels": [5]},
    ]

    def components(d):
        graph = nx.Graph()
        graph.add_nodes_from(d.get("nodes", []))
        graph.add_edges_from(d["edges"])
        return sorted(sorted(c) for c in nx.connected_components(graph))

    yield "networkx-components", "/connected-components", components, [
        {"edges": []},
        {"nodes": ["x", "y"], "edges": []},
        {"edges": [["b", "a"], ["a", "b"], ["b", "b"]]},
        {"nodes": ["孤"], "edges": [["a", "b"], ["x", "y"], ["b", "c"]]},
        {
            "nodes": [str(i) for i in range(60)],
            "edges": [[str(rng.randrange(50)), str(rng.randrange(50))] for _ in range(65)],
        },
    ]

    yield "sympy-divisors", "/divisors", lambda d: [int(x) for x in divisors(**d)], [
        {"n": n, "proper": p}
        for n in (0, 1, -1, 2, -36, 49, 360, 2147483647, -2147483648)
        for p in (False, True)
    ]

    def convert(d):
        batch = np.array(d["colors"], dtype=float).reshape(-1, 3)
        return getattr(colors, d["direction"])(batch).tolist()

    yield "matplotlib-colors", "/colors", convert, [
        {"direction": mode, "colors": batch}
        for mode in ("hsv_to_rgb", "rgb_to_hsv")
        for batch in (
            [],
            [[1, 1, 1], [0, 0, 0], [0.7, 0.7, 0.7]],
            [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
            [[i / 6, 1, 0.8] for i in range(7)],
            [[rng.random() for _ in range(3)] for _ in range(50)],
        )
    ]

    def grams(d):
        return [
            list(g) for g in ngrams(d["tokens"], **{k: v for k, v in d.items() if k != "tokens"})
        ]

    yield "nltk-ngrams", "/ngrams", grams, [
        {
            "tokens": tokens,
            "n": n,
            "pad_left": left,
            "pad_right": right,
            "left_pad_symbol": "<s>",
            "right_pad_symbol": None,
        }
        for tokens in ([], ["x", "月", "z"])
        for n in (0, 1, 2, 4)
        for left, right in ((False, False), (True, False), (False, True), (True, True))
    ]

    def text(d):
        return BeautifulSoup(d["html"], "html5lib").get_text(
            d.get("separator", ""), d.get("strip", False)
        )

    yield "beautifulsoup-text", "/get-text", text, [
        {"html": html, "separator": sep, "strip": strip}
        for html in (
            "",
            "<p>Hello <b>world</b>!</p>",
            "<p>猫 &amp; A<!-- hidden --> B<br>C",
            "<script>A</script><style>B</style>",
            "<table>x<tr><td>1<td>2</table>",
            "<p>a<i>   </i>b</p>",
            "<noscript><b>a</b></noscript>",
            "<pre>  a\n b  </pre>",
            "<svg><text>map</text></svg>",
        )
        for sep, strip in (("", False), ("|", False), ("\n", True))
    ]


def close_result(actual, expected):
    if isinstance(expected, float):
        return isinstance(actual, (float, int)) and math.isclose(
            actual, expected, rel_tol=1e-12, abs_tol=1e-13
        )
    if isinstance(expected, list):
        return (
            isinstance(actual, list)
            and len(actual) == len(expected)
            and all(close_result(a, e) for a, e in zip(actual, expected))
        )
    return actual == expected


def compare(crate, route, reference, cases):
    with server(crate) as base:
        for data in cases:
            try:
                expected = reference(data)
            except ValueError:
                status, _, body = fetch(
                    base + route, {"Content-Type": "application/json"}, json.dumps(data).encode()
                )
                assert status == 422, (crate, data, status, body)
                continue
            status, media, body = fetch(
                base + route, {"Content-Type": "application/json"}, json.dumps(data).encode()
            )
            assert status == 200 and media == "application/json", (crate, data, status, body[:500])
            assert close_result(json.loads(body), expected), (crate, data, body, expected)
    return len(cases)


def images():
    from PIL import Image, ImageOps

    count = 0
    with server("pillow-orientation") as base:
        for size, mode in [
            ((1, 1), "L"),
            ((3, 5), "RGBA"),
            ((4, 2), "RGB"),
            ((1, 7), "LA"),
            ((7, 1), "RGBA"),
        ]:
            data = random.Random(20).randbytes(size[0] * size[1] * len(mode))
            image = Image.frombytes(mode, size, data)
            raw = BytesIO()
            image.save(raw, format="PNG")
            for op in ("flip", "mirror"):
                expected = getattr(ImageOps, op)(image.convert("RGBA"))
                status, media, body = fetch(
                    base + "/" + op, {"Content-Type": "image/png"}, raw.getvalue()
                )
                assert status == 200 and media == "image/png"
                with Image.open(BytesIO(body)) as actual:
                    assert (
                        actual.mode == "RGBA"
                        and actual.size == size
                        and actual.tobytes() == expected.tobytes()
                    )
                count += 1
    return count


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--port", help="run one Rust crate by name")
    args = cli.parse_args()
    for line in Path(__file__).with_name("requirements-libraries.txt").read_text().splitlines():
        name, want = line.split("==")
        assert version(name) == want, (name, version(name), want)
    counts = {}
    for crate, route, ref, cases in samples(random.Random(42)):
        if args.port is None or args.port == crate:
            counts[crate] = compare(crate, route, ref, cases)
    if args.port in (None, "pillow-orientation"):
        counts["pillow-orientation"] = images()
    if not counts:
        cli.error("unknown port")
    for crate, n in counts.items():
        print(f"{crate}: {n} cases passed")
    print(f"{sum(counts.values())} cases passed across {len(counts)} ports")


if __name__ == "__main__":
    with TemporaryDirectory() as cache:
        os.environ.setdefault("MPLCONFIGDIR", cache)
        main()
