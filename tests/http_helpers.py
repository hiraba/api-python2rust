from contextlib import contextmanager
import json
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
