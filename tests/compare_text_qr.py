"""Compare mini-tools JSON and independently decode Python/Rust QR images."""
from io import BytesIO
import json
from pathlib import Path
import runpy
from urllib.parse import urlencode

from fastapi.testclient import TestClient
from PIL import Image
from qrgen_api.main import app
import resvg_py
import zxingcpp

from http_helpers import fetch, server


def compare_text():
    root = Path(__file__).resolve().parents[1]
    handle = runpy.run_path(str(root / "ports/text-processing/mini-tools/tests/reference/server.py"))["handle"]
    cases = [
        ("/slug", {"text": "Crème Ａ + B!"}), ("/slug", {"text": "日本語"}),
        ("/slug", {"text": "a" * 79 + " b"}), ("/slug", {}),
        ("/slug", [("text", "first"), ("text", "final")]),
        ("/hash", {"text": "hello"}), ("/hash", {"text": "abc", "algo": "md5"}),
        ("/hash", {"text": "abc", "algo": "SHA-1"}), ("/hash", {"text": "🌸", "algo": "SHA-512"}),
        ("/hash", {"text": "abc", "algo": "unknown"}), ("/hash", {"text": ""}),
        ("/b64", {"text": "星 + /"}), ("/b64", {"text": "5pif", "op": "DECODE"}),
        ("/b64", {"text": "/w==", "op": "decode"}), ("/b64", {"text": "!", "op": "decode"}),
        ("/b64", {"text": "Zm9v===", "op": "decode"}), ("/b64", {"text": "Zh==", "op": "decode"}),
        ("/b64", {"text": "a", "op": "other"}), ("/b64", {}),
    ]
    with server("mini-text-tools") as base:
        for path, args in cases:
            route = path + "?" + urlencode(args)
            status, body, media = handle("GET", route)
            actual, mime, data = fetch(base + route)
            assert (actual, mime, json.loads(data)) == (status, media, json.loads(body)), route
    return len(cases)


def inspect_image(body, mime, args):
    if mime == "image/svg+xml":
        body = resvg_py.svg_to_bytes(svg_string=body.decode(), skip_system_fonts=True)
    with Image.open(BytesIO(body)) as src:
        image = src.convert("RGB")
    scale = args.get("size", 8)
    border = args.get("border", 4)
    assert image.width == image.height and image.width % scale == 0
    fg, bg = [bytes.fromhex(color[1:]) for color in (args.get("fg", "#000000"), args.get("bg", "#ffffff"))]
    assert set(image.getdata()) == {tuple(fg), tuple(bg)}
    # The top left finder pattern starts just inside the quiet zone.
    assert image.getpixel((border * scale, border * scale)) == tuple(fg)
    if border:
        assert image.getpixel((border * scale - 1, border * scale)) == tuple(bg)
    barcode = zxingcpp.read_barcode(image)
    assert barcode and barcode.text == args["text"], (mime, args)


def compare_qr():
    cases = [
        ("GET", {"text": "12345"}),
        ("GET", {"text": "https://example.org/ticket/123", "ec": "H", "size": 5}),
        ("POST", {"text": "東京駅 / 入口", "format": "svg", "fg": "#152242", "bg": "#ffffee", "size": 7, "border": 3}),
        ("GET", {"text": "hello world", "format": "SVG", "ec": "q", "border": 0}),
        ("POST", {"text": "invoice-42", "ec": "L", "format": "png"}),
        ("GET", {"text": "hello", "size": 1}), ("GET", {"text": "hello", "border": 21}),
        ("POST", {"text": "", "format": "png"}), ("GET", {}),
        ("GET", {"text": "hello", "format": "jpg"}), ("GET", {"text": "hello", "ec": "X"}),
        ("POST", {"text": "hello", "fg": "#bad"}), ("POST", {"text": "x" * 2001}),
    ]
    with TestClient(app) as reference, server("qrgen-api-rs", MAX_TEXT_LEN="2000") as base:
        status, media, body = fetch(base + "/health")
        ref = reference.get("/health")
        assert (status, media, json.loads(body)) == (ref.status_code, ref.headers["content-type"], ref.json())
        for method, args in cases:
            if method == "GET":
                route = "/qr?" + urlencode(args)
                ref = reference.get(route)
                status, media, body = fetch(base + route)
            else:
                ref = reference.post("/qr", json=args)
                status, media, body = fetch(base + "/qr", {"Content-Type": "application/json"}, json.dumps(args).encode())
            assert (status, media) == (ref.status_code, ref.headers["content-type"]), (args, ref.text[:80])
            if status == 200:
                inspect_image(body, media, args)
                inspect_image(ref.content, media, args)
            else:
                assert status == 422
                assert json.loads(body)["error"] == ref.json()["error"], args
    return len(cases) + 1


if __name__ == "__main__":
    print(f"mini-tools: {compare_text()} comparisons passed")
    print(f"qrgen-api: {compare_qr()} comparisons passed")
