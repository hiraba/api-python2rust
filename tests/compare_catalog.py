"""Live comparisons. Run one port with its pinned Python upstream installed."""
import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time
from urllib.error import URLError

from http_helpers import fetch, server


def compare_json(base, route, status, expected=None, headers=None):
    actual, media, body = fetch(base + route, headers)
    assert actual == status, (route, actual, status, body[:300])
    if expected is not None:
        assert media == "application/json" and json.loads(body) == expected, (route, body, expected)


def beets(tmp):
    os.environ["BEETSDIR"] = str(tmp)
    from beets.library import Item, Library
    from beetsplug.web import app

    path = tmp / "library.db"
    library = Library(str(path))
    library.add_album(
        [
            Item(
                title=title,
                album="Harbor",
                artist="Aster",
                disc=1,
                track=i,
                path=os.fsencode(tmp / f"{i}.flac"),
            )
            for i, title in [(2, "Night"), (1, "Morning")]
        ]
    )
    song = tmp / "solo.flac"
    song.write_bytes(b"size fixture")
    single = Item(title="星", artist="Solo", genres=["Jazz", "Folk"], path=os.fsencode(song))
    single["mood"] = "calm"
    library.add(single)
    app.config["lib"] = library
    client = app.test_client()

    with server("beets-library", BEETS_DB=str(path)) as base:
        for route in ("/stats", "/item/", "/item/1", "/item/3", "/item/999"):
            ref = client.get(route)
            expected = ref.get_json(silent=True)
            compare_json(base, route, ref.status_code, expected)
    return 5


@contextmanager
def thumbor_server(tmp):
    config = tmp / "thumbor.conf"
    config.write_text(
        f"LOADER = 'thumbor.loaders.file_loader'\nFILE_LOADER_ROOT_PATH = {str(tmp)!r}\n"
        "ALLOW_UNSAFE_URL = True\nENGINE = 'thumbor.engines.pil'\n"
        "RESULT_STORAGE = 'thumbor.result_storages.no_storage'\n"
    )
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        sock.listen()
        sock.setblocking(False)
        base = f"http://127.0.0.1:{sock.getsockname()[1]}"
        executable = Path(sys.executable).with_name("thumbor")
        child = subprocess.Popen(
            [executable, "-f", str(sock.fileno()), "-c", str(config)], pass_fds=(sock.fileno(),)
        )
        try:
            deadline = time.monotonic() + 30
            while time.monotonic() < deadline:
                if child.poll() is not None:
                    raise RuntimeError("Python Thumbor exited during startup")
                try:
                    if fetch(base + "/healthcheck")[0] == 200:
                        break
                except (TimeoutError, URLError):
                    pass
                time.sleep(0.05)
            else:
                raise RuntimeError("Python Thumbor failed to start")
            yield base
        finally:
            child.terminate()
            child.wait(timeout=10)


def thumbor(tmp):
    from io import BytesIO
    from PIL import Image, ImageDraw

    for name, (w, h) in {"wide": (320, 160), "tall": (75, 240), "small": (24, 18)}.items():
        img = Image.new("RGB", (w, h), "red")
        draw = ImageDraw.Draw(img)
        draw.rectangle((w // 2, 0, w - 1, h - 1), fill="blue")
        draw.rectangle((0, h // 2, w // 2 - 1, h - 1), fill="green")
        draw.rectangle((w // 2, h // 2, w - 1, h - 1), fill="yellow")
        img.save(tmp / f"{name}.png")
    with thumbor_server(tmp) as py, server("thumbor-fit", IMAGE_ROOT=str(tmp)) as rust:
        for suffix in (
            "120x80/wide.png",
            "120x80/tall.png",
            "120x80/small.png",
            "13x13/wide.png",
            "120x80/missing.png",
        ):
            route = "/unsafe/fit-in/" + suffix
            status, media, ref = fetch(py + route)
            actual, mime, body = fetch(rust + route)
            expected = 404 if suffix.endswith("/missing.png") else 200
            assert actual == status == expected, (route, actual, status, expected)
            if status == 200:
                assert mime == media == "image/png"
                with Image.open(BytesIO(ref)) as a, Image.open(BytesIO(body)) as b:
                    assert a.size == b.size, (route, a.size, b.size)
                    w, h = a.size
                    for point in ((0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)):
                        assert a.convert("RGB").getpixel(point) == b.convert("RGB").getpixel(point)
    return 5


def healthchecks(tmp):
    os.environ.update(
        DJANGO_SETTINGS_MODULE="hc.settings",
        DB_NAME=str(tmp / "hc.db"),
        SECRET_KEY="ephemeral-fixture-only",
        ALLOWED_HOSTS="testserver",
    )
    import django

    django.setup()
    from django.core.management import call_command
    from django.contrib.auth.models import User
    from django.test import Client
    from hc.accounts.models import Project
    from hc.api.models import Check

    call_command("migrate", verbosity=0)
    key = "r" * 32
    p = Project.objects.create(
        owner=User.objects.create(username="tester"), api_key_readonly=key, badge_key="first"
    )
    for name, tags in [("Backup", "ops daily"), ("Build", "ops ci")]:
        Check.objects.create(project=p, name=name, slug=name.lower(), tags=tags)
    other = Project.objects.create(owner=User.objects.create(username="other"), badge_key="second")
    Check.objects.create(project=other, name="Unrelated")
    client = Client()
    path = "/api/v1/checks/"
    snapshot = client.get(path, HTTP_X_API_KEY=key).json()
    assert {row["name"] for row in snapshot["checks"]} == {"Backup", "Build"}
    # Ensure adding an unexpected field to an import cannot expand the read-only API.
    for row in snapshot["checks"]:
        row["ping_url"] = "private-field"
        row["uuid"] = "private-field"
    file = tmp / "checks.json"
    file.write_text(json.dumps(snapshot))
    with server("healthchecks-list", CHECKS_READ_KEY=key, CHECKS_FILE=str(file)) as base:
        for query, sent in [
            ("", key),
            ("?tag=ops", key),
            ("?tag=ops&tag=ci", key),
            ("?tag=op", key),
            ("?slug=backup", key),
            ("?tag=other", key),
            ("", None),
            ("", "x" * 32),
        ]:
            header = {"X-Api-Key": sent} if sent else {}
            ref = client.get(path + query, headers=header)
            compare_json(base, path + query, ref.status_code, ref.json(), header)
    return 8


def wger(tmp):
    os.environ["DJANGO_SETTINGS_MODULE"] = "settings.ci"
    from django.conf import settings

    settings.DATABASES["default"]["NAME"] = str(tmp / "wger.db")
    settings.ALLOWED_HOSTS = ["testserver"]
    settings.CACHES = {"default": {"BACKEND": "django.core.cache.backends.locmem.LocMemCache"}}
    import django

    django.setup()
    from django.db import connection
    from rest_framework.test import APIRequestFactory
    from wger.exercises.models import Equipment, ExerciseCategory
    from wger.exercises.api.views import EquipmentViewSet, ExerciseCategoryViewSet

    factory = APIRequestFactory()
    with connection.schema_editor() as schema:
        schema.create_model(Equipment)
        schema.create_model(ExerciseCategory)
    views = {}
    for model, view, name, names in [
        (Equipment, EquipmentViewSet, "equipment", ("Mat", "Bar", "Bench")),
        (ExerciseCategory, ExerciseCategoryViewSet, "exercisecategory", ("Core", "Arms")),
    ]:
        views[name] = view.as_view({"get": "list"})
        for item in names:
            model.objects.create(name=item)
    with server("wger-catalog", WGER_DB=str(tmp / "wger.db")) as base:
        n = 0
        for name, view in views.items():
            for query in (
                "",
                "?limit=1",
                "?limit=1&offset=1",
                "?limit=1&offset=20",
                "?name=Mat",
                "?limit=9999",
            ):
                route = f"/api/v2/{name}/" + query
                ref = view(factory.get(route))
                assert ref.status_code == 200, ref.data
                compare_json(base, route, ref.status_code, ref.data, {"Host": "testserver"})
                n += 1
    return n


def anitya(tmp):
    from anitya import app, config
    from anitya.db import db, models

    uri = "sqlite:///" + str(tmp / "anitya.db")
    cfg = dict(config.config, TESTING=True, DB_URL=uri, SQLALCHEMY_DATABASE_URI=uri)
    flask = app.create(cfg)
    with flask.app_context():
        models.Base.metadata.create_all(db.manager.engine)
        for i, name in enumerate(("Cedar", "Aster", "Birch"), 1):
            version = f"1.{i}"
            project = models.Project(
                name=name,
                homepage=f"https://example.org/{name}",
                backend="custom",
                ecosystem_name="pypi",
                latest_version=version,
            )
            db.session.add(project)
            db.session.flush()
            db.session.add(models.ProjectVersion(project_id=project.id, version=version))
        db.session.commit()
    client = flask.test_client()
    path = "/api/v2/projects/"
    projects = list(reversed(client.get(path).get_json()["items"]))
    assert len(projects) == 3
    datafile = tmp / "projects.json"
    datafile.write_text(json.dumps(projects))
    cases = (
        "",
        "?page=1&items_per_page=2",
        "?page=2&items_per_page=2",
        "?page=3&items_per_page=2",
        "?name=bIRch",
        "?ecosystem=https%3A%2F%2FEXAMPLE.ORG%2FASTER",
        "?name=missing",
        "?page=0",
        "?page=q",
        "?items_per_page=0",
        "?items_per_page=251",
    )
    with server("anitya-projects", PROJECTS_FILE=str(datafile)) as base:
        for query in cases:
            ref = client.get(path + query)
            compare_json(base, path + query, ref.status_code, ref.get_json())
    return len(cases)


PORTS = {
    "beets": beets,
    "thumbor": thumbor,
    "healthchecks": healthchecks,
    "wger": wger,
    "anitya": anitya,
}
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("port", choices=PORTS)
    parser.add_argument(
        "--source", type=Path, help="pinned checkout (required for Django project settings)"
    )
    options = parser.parse_args()
    if options.source:
        sys.path.insert(0, str(options.source.resolve()))
    with tempfile.TemporaryDirectory() as directory:
        count = PORTS[options.port](Path(directory))
    print(f"{options.port}: {count} upstream comparisons passed")
