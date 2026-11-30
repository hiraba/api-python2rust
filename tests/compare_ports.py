"""Exercise the Rust servers and the upstream Python APIs with the same inputs."""
import asyncio
from contextlib import closing, contextmanager
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import tempfile
from urllib.error import HTTPError
from urllib.request import Request, urlopen
from uuid import UUID

from datasette.app import Datasette
from httpbin import app as httpbin


@contextmanager
def server(binary, **env):
    metadata = subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version=1"])
    target = Path(json.loads(metadata)["target_directory"])
    executable = binary + (".exe" if os.name == "nt" else "")
    with subprocess.Popen([target / "debug" / executable], stdout=subprocess.PIPE, text=True,
                          env={**os.environ, **env, "BIND_ADDR": "127.0.0.1:0"}) as child:
        try:
            url = child.stdout.readline().strip()
            if not url:
                raise RuntimeError(f"{binary} failed to start")
            yield url
        finally:
            child.terminate()


def fetch(url, headers=None):
    request = Request(url, headers=headers or {})
    try:
        response = urlopen(request, timeout=5)
    except HTTPError as exc:
        response = exc
    with response:
        return response.status, response.headers.get_content_type(), response.read()


def compare_httpbin():
    python = httpbin.test_client()
    with server("httpbin-inspect") as base:
        for path, headers in [
            ("/ip", {}), ("/ip", {"X-Forwarded-For": "192.0.2.1, 192.0.2.2"}),
            ("/user-agent", {"User-Agent": "port-check/1"}), ("/robots.txt", {}), ("/uuid", {}),
        ]:
            ref = python.get(path, headers=headers, environ_overrides={"REMOTE_ADDR": "127.0.0.1"})
            status, media, body = fetch(base + path, headers)
            assert (status, media) == (ref.status_code, ref.mimetype), path
            if path == "/uuid":
                assert set(json.loads(body)) == set(ref.json) == {"uuid"}
                assert UUID(json.loads(body)["uuid"]).version == UUID(ref.json["uuid"]).version == 4
            elif media == "application/json":
                assert json.loads(body) == ref.json, path
            else:
                assert body == ref.data, path
        assert fetch(base + "/anything")[0] == 404


async def compare_datasette(path):
    with closing(sqlite3.connect(path)) as conn:
        conn.executescript("""
            CREATE TABLE books (id INTEGER PRIMARY KEY, title TEXT, content BLOB);
            INSERT INTO books VALUES (3, '星', X'FF01'), (1, NULL, X'6162');
            CREATE TABLE tags (tag TEXT);
            INSERT INTO tags VALUES ('A'), ('B');
            CREATE TABLE empty (id INTEGER PRIMARY KEY);
            CREATE TABLE pairs (a TEXT, b INTEGER, PRIMARY KEY (b,a));
            INSERT INTO pairs VALUES ('z', 1), ('a', 2), ('b', 1);
        """)
    ds = Datasette([str(path)])
    with server("datasette-rows", DATABASE_PATH=str(path)) as base:
        for suffix in [
            "books.json?_shape=array", "books.json?_shape=array&_size=1",
            "books.json?_shape=arrayfirst", "tags.json?_shape=array",
            "tags.json?_shape=arrayfirst", "empty.json?_shape=array",
            "pairs.json?_shape=array",
        ]:
            route = "/data/" + suffix
            ref = await ds.client.get(route)
            status, media, body = fetch(base + route)
            assert status == ref.status_code == 200, (route, body, ref.text)
            assert media == ref.headers["content-type"].split(";")[0]
            assert json.loads(body) == ref.json(), (route, body, ref.text)
        for route, expected in [
            ("missing.json?_shape=array", 404), ("books.json?_shape=bogus", 400),
            ("books.json?_shape=array&_size=1001", 400),
            ("books.json?_shape=array&unknown=ignored", 400),
        ]:
            assert fetch(base + "/data/" + route)[0] == expected, route


if __name__ == "__main__":
    compare_httpbin()
    with tempfile.TemporaryDirectory() as directory:
        asyncio.run(compare_datasette(Path(directory) / "data.db"))
    print("httpbin and Datasette: 12 upstream comparisons and 5 scope checks passed")
