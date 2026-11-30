"""Compare a freshly started Rust server with the upstream Flask test client."""
import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
from urllib.error import HTTPError
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]
JSON = "application/json"
FORM = "application/x-www-form-urlencoded"

CASES = [
    ("GET", "/todos"),
    ("GET", "/todos/todo1"),
    ("GET", "/todos/missing"),
    ("POST", "/todos", JSON, '{"task":"資料を読む"}'),
    ("GET", "/todos/todo4"),
    ("PUT", "/todos/todo4", FORM, "task=buy+milk%26eggs"),
    ("GET", "/todos/todo4"),
    ("PUT", "/todos/custom?task=query", FORM, "task=form"),
    ("PUT", "/todos/custom?task=query", JSON, '{"task":"JSON"}'),
    ("POST", "/todos?task=first&task=second"),
    ("PUT", "/todos/custom", JSON, "{}"),
    ("PUT", "/todos/custom", JSON, '{"task":123}'),
    ("PUT", "/todos/custom", JSON, '{"task":""}'),
    ("PUT", "/todos/custom", JSON, '{"task":[]}'),
    ("PUT", "/todos/custom", "application/vnd.todo+json", '{"task":"vendor"}'),
    ("PUT", "/todos/custom", FORM, "task=first&task=second"),
    ("PUT", "/todos/custom?task=fallback", JSON, "{}"),
    ("PUT", "/todos/custom?task=fallback", JSON, '{"task":null}'),
    ("PUT", "/todos/custom", JSON, '{"task":null}'),
    ("PUT", "/todos/custom", JSON, '{"task":false}'),
    ("PUT", "/todos/custom", JSON, '{"task":["one","two"]}'),
    ("PUT", "/todos/custom", "multipart/form-data; boundary=part",
     '--part\r\nContent-Disposition: form-data; name="task"\r\n\r\nメモ\r\n--part--\r\n'),
    ("PUT", "/todos/custom", JSON, "{"),
    ("GET", "/todos/custom"),
    ("DELETE", "/todos/custom"),
    ("DELETE", "/todos/custom"),
    ("DELETE", "/todos/todo2"),
    ("POST", "/todos", FORM, "task=reused"),
    ("GET", "/todos"),
    ("PATCH", "/todos"),
    ("HEAD", "/todos/todo1"),
    ("OPTIONS", "/todos/todo1"),
]


def decoded(body):
    return json.loads(body) if body else None


def compare(upstream):
    flask = runpy.run_path(upstream)["app"].test_client()
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], cwd=ROOT
    )
    binary = "todo-api.exe" if os.name == "nt" else "todo-api"
    executable = Path(json.loads(metadata)["target_directory"]) / "debug" / binary
    with subprocess.Popen([executable], env={**os.environ, "BIND_ADDR": "127.0.0.1:0"},
                          stdout=subprocess.PIPE, text=True) as server:
        try:
            base = server.stdout.readline().strip()
            if not base:
                raise RuntimeError("Rust server failed to start")
            for method, path, *content in CASES:
                headers = {"Content-Type": content[0]} if content else {}
                body = content[1].encode() if content else None
                reference = flask.open(path, method=method, headers=headers, data=body)
                request = Request(base + path, data=body, headers=headers, method=method)
                try:
                    response = urlopen(request, timeout=5)
                except HTTPError as exc:
                    response = exc
                with response:
                    expected = reference.status_code, decoded(reference.data)
                    actual = response.status, decoded(response.read())
                    if actual != expected:
                        raise AssertionError((method, path, expected, actual))
                    if expected[1] is not None:
                        assert response.headers.get_content_type() == reference.mimetype
                    if method in ("OPTIONS", "PATCH"):
                        allow = {m.strip() for m in response.headers["Allow"].split(",")}
                        assert allow == set(reference.allow), (method, path, allow, reference.allow)
        finally:
            server.terminate()
    print(f"{len(CASES)} HTTP comparisons passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("upstream", nargs="?", type=Path,
                        default=ROOT / "tests/reference/todo.py",
                        help="upstream todo.py (defaults to the bundled reference)")
    compare(str(parser.parse_args().upstream))
