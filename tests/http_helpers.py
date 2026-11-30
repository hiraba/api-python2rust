from contextlib import contextmanager
import json
import math
import os
from pathlib import Path
import subprocess
from urllib.error import HTTPError
from urllib.request import Request, urlopen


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


def fetch(url, headers=None, data=None):
    request = Request(url, headers=headers or {}, data=data)
    try:
        response = urlopen(request, timeout=5)
    except HTTPError as exc:
        response = exc
    with response:
        return response.status, response.headers.get_content_type(), response.read()


def equivalent(actual, expected):
    if isinstance(expected, bool):
        return actual is expected
    if isinstance(expected, (int, float)):
        return type(actual) in (int, float) and math.isclose(
            actual, expected, rel_tol=1e-12, abs_tol=1e-12
        )
    if isinstance(expected, (tuple, list)):
        return (
            isinstance(actual, list)
            and len(actual) == len(expected)
            and all(equivalent(a, b) for a, b in zip(actual, expected))
        )
    if isinstance(expected, dict):
        return (
            isinstance(actual, dict)
            and actual.keys() == expected.keys()
            and all(equivalent(actual[k], v) for k, v in expected.items())
        )
    return actual == expected
