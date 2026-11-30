"""Compare the four file and service discovery ports against pinned Python servers."""
import argparse
from contextlib import contextmanager
from datetime import datetime
import json
import logging
import os
from pathlib import Path
import secrets
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from urllib.error import HTTPError, URLError
from urllib.parse import urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener, urlopen
from xml.etree import ElementTree

from http_helpers import server


def request(url, headers=None):
    try:
        result = urlopen(Request(url, headers=headers or {}), timeout=5)
    except HTTPError as error:
        result = error
    with result:
        return result.status, result.headers, result.read()


def pypiserver(tmp, source):
    import pypiserver as py
    from bs4 import BeautifulSoup
    from webtest import TestApp

    fixtures = {
        "foo_bar-1.0.tar.gz": b"",
        "foo_bar-1.10.tar.gz": b"another release",
        "archives/foo_bar-1.2-py3-none-any.whl": b"wheel fixture",
        "Else-2.0.zip": b"archive",
        "README.txt": b"ignore",
    }
    for filename, data in fixtures.items():
        p = tmp / filename
        p.parent.mkdir(exist_ok=True)
        p.write_bytes(data)
    app = TestApp(
        py.app(
            roots=[tmp],
            authenticate=[],
            password_file=".",
            backend_arg="simple-dir",
            disable_fallback=True,
        )
    )

    def links(body):
        return [(a["href"], a.text) for a in BeautifulSoup(body, "html.parser").select("a[href]")]

    checks = 0
    with server("pypiserver-index", PACKAGE_ROOT=str(tmp)) as base:
        for route, expected in [
            ("/simple/", 200),
            ("/simple/foo-bar/", 200),
            ("/simple/else/", 200),
            ("/simple/missing/", 404),
        ]:
            ref = app.get(route, expect_errors=True)
            status, headers, body = request(base + route)
            assert status == ref.status_int == expected, route
            assert headers.get_content_type() == ref.content_type == "text/html"
            if expected == 200:
                assert links(body) == links(ref.body), (route, links(body), links(ref.body))
            if route == "/simple/foo-bar/":
                assert len(links(body)) == 3
                for href, _ in links(body):
                    path = urlsplit(href).path
                    code, _, data = request(base + path)
                    assert (
                        code == 200
                        and data == app.get(path).body == fixtures[path.removeprefix("/packages/")]
                    )
                    checks += 1
            checks += 1

        class NoRedirect(HTTPRedirectHandler):
            def redirect_request(self, req, fp, code, msg, headers, newurl):
                return None

        opener = build_opener(NoRedirect())
        for path, expected in [
            ("/simple/Foo_Bar", "/simple/Foo_Bar/"),
            ("/simple/Foo_Bar/", "/simple/foo-bar/"),
        ]:
            ref = app.get(path, status=301)
            try:
                opener.open(base + path, timeout=5).close()
            except HTTPError as err:
                with err:
                    assert err.code == 301
                    assert (
                        urlsplit(err.headers["Location"]).path
                        == urlsplit(ref.location).path
                        == expected
                    )
            else:
                raise AssertionError(f"Expected redirect at {path}")
            checks += 1
    return checks


@contextmanager
def jupyter_reference(tmp, root, token):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    base = f"http://127.0.0.1:{port}"
    env = dict(
        os.environ,
        JUPYTER_TOKEN=token,
        JUPYTER_CONFIG_DIR=str(tmp / "config"),
        JUPYTER_RUNTIME_DIR=str(tmp / "runtime"),
        JUPYTER_DATA_DIR=str(tmp / "data"),
        IPYTHONDIR=str(tmp / "ipython"),
    )
    with (tmp / "jupyter.log").open("w+") as log:
        proc = subprocess.Popen(
            [
                sys.executable,
                "-m",
                "jupyter_server",
                "--no-browser",
                "--ServerApp.ip=127.0.0.1",
                f"--ServerApp.port={port}",
                "--ServerApp.port_retries=0",
                f"--ServerApp.root_dir={root}",
                "--ServerApp.allow_root=True",
                "--ServerApp.jpserver_extensions={}",
            ],
            env=env,
            stdout=log,
            stderr=log,
        )
        try:
            deadline = time.monotonic() + 60
            while time.monotonic() < deadline and proc.poll() is None:
                try:
                    if request(base + "/api", {"Authorization": "token " + token})[0] == 200:
                        break
                except (TimeoutError, URLError):
                    pass
                time.sleep(0.1)
            else:
                log.seek(0)
                raise RuntimeError(log.read().replace(token, "[test token]"))
            yield base
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=8)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()


def jupyter(tmp, source):
    root = tmp / "notebooks"
    folder = root / "math"
    folder.mkdir(parents=True)
    nb = {
        "nbformat": 4,
        "nbformat_minor": 5,
        "metadata": {},
        "cells": [
            {"id": "first", "cell_type": "markdown", "metadata": {}, "source": ["One\n", "二"]},
            {
                "id": "second",
                "cell_type": "code",
                "metadata": {},
                "execution_count": 1,
                "source": "print(1)",
                "outputs": [{"output_type": "stream", "name": "stdout", "text": ["1", "\n"]}],
            },
        ],
    }
    (folder / "sample.ipynb").write_text(json.dumps(nb))
    token = secrets.token_urlsafe(24)
    auth = {"Authorization": "token " + token, "Accept": "application/json"}
    cases = [
        ("/math/sample.ipynb?content=1", 200),
        ("/math/sample.ipynb?content=0", 200),
        ("/math?content=0", 200),
        ("?content=0", 200),
        ("/math/missing.ipynb", 404),
        ("/math/sample.ipynb?content=2", 400),
        ("/math?content=1", 200),
    ]
    with jupyter_reference(tmp, root, token) as py, server(
        "jupyter-contents", NOTEBOOK_ROOT=str(root), JUPYTER_TOKEN=token
    ) as base:
        for route, expected in cases:
            path = "/api/contents" + route
            a, _, first = request(py + path, auth)
            b, media, second = request(base + path, auth)
            assert a == b == expected, (route, a, b, first, second)
            if a == 200:
                assert media.get_content_type() == "application/json"

                def project(model):
                    projected = {
                        k: model[k]
                        for k in ("name", "path", "type", "format", "content", "size", "mimetype")
                    }
                    if model["type"] == "directory" and model["content"] is not None:
                        projected["content"] = sorted(
                            (project(c) for c in model["content"]), key=lambda c: c["name"]
                        )
                    for k in ("last_modified", "created"):
                        assert datetime.fromisoformat(model[k].replace("Z", "+00:00")).tzinfo
                    return projected

                assert project(json.loads(first)) == project(json.loads(second)), (
                    route,
                    first,
                    second,
                )
        for header in (
            {"Accept": "application/json"},
            {"Authorization": "token invalid", "Accept": "application/json"},
        ):
            path = "/api/contents/math/sample.ipynb"
            assert request(py + path, header)[0] == request(base + path, header)[0] == 403
    return len(cases) + 2


def radicale(tmp, source):
    from radicale.tests.test_base import TestBaseRequests, get_file_content

    py = TestBaseRequests()
    py.setup_method()
    try:
        logging.disable(logging.INFO)
        py.mkcalendar("/calendar.ics/")
        py.put("/calendar.ics/event1.ics", get_file_content("event1.ics"))
        root = Path(py.colpath) / "collection-root"
        with server("radicale-events", CALENDAR_ROOT=str(root)) as base:
            previous = None
            for filename in ("event1.ics", "event1.ics", "missing.ics"):
                route = "/calendar.ics/" + filename
                expected = 404 if filename == "missing.ics" else 200
                status, ref_headers, data = py.request_raw("GET", route, check=expected)
                actual, headers, body = request(base + route)
                assert actual == status == expected
                if actual == 200:
                    assert headers["Content-Type"] == ref_headers["Content-Type"]
                    assert body == data and b"UID:event1\r\n" in body
                    assert headers["ETag"] == ref_headers["ETag"] and (
                        previous is None or previous == headers["ETag"]
                    )
                    previous = headers["ETag"]
        return 3
    finally:
        py.teardown_method()


def mapproxy(tmp, source):
    from mapproxy.wsgiapp import make_wsgi_app
    from webtest import TestApp

    config = tmp / "layer.yaml"
    shutil.copyfile(source / "mapproxy/test/system/fixture/layer.yaml", config)
    py = TestApp(make_wsgi_app(str(config)))

    def projection(body):
        xml = ElementTree.fromstring(body)
        layer_names = [el.text for el in xml.findall(".//Layer/Name")]
        assert len(layer_names) == 15
        link = xml.find("./Capability/Request/GetMap/DCPType/HTTP/Get/OnlineResource")
        return (
            xml.tag,
            xml.get("version"),
            xml.findtext("Service/Title"),
            layer_names,
            [el.text for el in xml.findall("./Capability/Request/GetMap/Format")],
            link.attrib["{http://www.w3.org/1999/xlink}href"],
        )

    with server("mapproxy-capabilities", MAPPROXY_CONFIG=str(config)) as base:
        for query, expected in [
            ("SERVICE=WMS&VERSION=1.1.1&REQUEST=GetCapabilities", 200),
            ("service=WMS&version=1.1.1&request=getcapabilities", 200),
            ("SERVICE=WMS&VERSION=1.1.1&REQUEST=invalid", 500),
        ]:
            path = "/service?" + query
            headers = {"Host": "maps.example.test:9000"}
            ref = py.get(path, headers=headers, expect_errors=True)
            status, media, body = request(base + path, headers)
            assert status == ref.status_int == expected, (query, status, ref.status_int)
            assert media.get_content_type() == ref.content_type
            if expected == 200:
                assert projection(body) == projection(ref.body), (
                    projection(body),
                    projection(ref.body),
                )
            else:
                assert (
                    ElementTree.fromstring(body).findtext("ServiceException").strip()
                    == ElementTree.fromstring(ref.body).findtext("ServiceException").strip()
                )
    return 3


PORTS = {"pypiserver": pypiserver, "jupyter": jupyter, "radicale": radicale, "mapproxy": mapproxy}
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("port", choices=PORTS)
    parser.add_argument("--source", type=Path, required=True)
    args = parser.parse_args()
    source = args.source.resolve()
    sys.path.insert(0, str(source))
    with tempfile.TemporaryDirectory() as temp:
        count = PORTS[args.port](Path(temp), source)
    print(f"{args.port}: {count} compatibility checks passed")
