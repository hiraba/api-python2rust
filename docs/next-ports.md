# Python reference fixtures for four Rust ports

[日本語](#日本語)

These four Rust ports are available in the workspace. The recipes below reproduce the upstream baselines used to define their first compatibility tests. Each crate README explains how to start its Rust server.

| Order | Use case | Rust crate | Directory |
| --- | --- | --- | --- |
| 1 | Distribute Python packages | `pypiserver-index` | [ports/package-index/pypiserver/](../ports/package-index/pypiserver/) |
| 2 | Browse Jupyter notebooks | `jupyter-contents` | [ports/notebook-files/jupyter-server/](../ports/notebook-files/jupyter-server/) |
| 3 | Read calendar events | `radicale-events` | [ports/calendar-sync/radicale/](../ports/calendar-sync/radicale/) |
| 4 | Discover map layers | `mapproxy-capabilities` | [ports/map-services/mapproxy/](../ports/map-services/mapproxy/) |

## Reproduce the Python references

Run the following shell function once in a disposable directory. Each recipe below starts from that directory and uses an independent virtual environment. Install Python 3.11 for the first three recipes and 3.12 for MapProxy. The tests create their own fixture data. On 2026-11-30 the selected upstream cases passed on macOS, with 4 for pypiserver, 50 for Jupyter Server (parameterized), 2 for Radicale and 2 for MapProxy. Jupyter’s tests bind to a temporary loopback port. These results describe the Python references.

```sh
prepare() {
    git init -q "$3" &&
    git -C "$3" fetch -q --depth=1 "https://github.com/$1.git" "$2" &&
    git -C "$3" checkout -q --detach FETCH_HEAD &&
    "$4" -m venv "$3/.venv"
}
```

### 1. pypiserver 2.4.3

Start here because a temporary directory and a WSGI test client exercise the complete index lookup. Place two empty files named `foo_bar-1.0.tar.gz` and `foo_bar-1.1.tar.gz` in the package root. Set `disable_fallback=True`. The observed `GET /simple/` response was 200 HTML with one link to `foo-bar/`. `GET /simple/foo-bar/` returned 200 with two links under `/packages/`, each retaining the original filename and ending in `#sha256=` plus the SHA-256 digest of zero bytes. `GET /simple/absent/` returned 404 HTML. Compare parsed links including their fragments. Uploads and archive installation are outside this milestone.

The Rust implementation needs directory traversal within a configured package root, package-name normalization, HTML escaping and SHA-256. The upstream server uses the zlib/libpng license and bundles Bottle under MIT. [Handler](https://github.com/pypiserver/pypiserver/blob/14d1e994dc4160ffb1cd36191a72dc5005cb9aef/pypiserver/_app.py) · [Reference tests](https://github.com/pypiserver/pypiserver/blob/14d1e994dc4160ffb1cd36191a72dc5005cb9aef/tests/test_app.py) · [License](https://github.com/pypiserver/pypiserver/blob/14d1e994dc4160ffb1cd36191a72dc5005cb9aef/LICENSE.txt)

```sh
prepare pypiserver/pypiserver 14d1e994dc4160ffb1cd36191a72dc5005cb9aef pypi python3.11
(cd pypi && .venv/bin/python -m pip install . pytest WebTest beautifulsoup4 &&
 .venv/bin/python -m pytest -q tests/test_app.py::test_simple_index \
   tests/test_app.py::test_simple_index_list tests/test_app.py::test_no_fallback \
   tests/test_app.py::test_simple_index_list_name_with_underscore)
```

### 2. Jupyter Server 2.21.1

Implement authenticated `GET /api/contents/{path}` for a configured notebook directory. Use a local token and fixture notebooks. With `content=1`, compare the 200 JSON fields `name`, `path`, `type=notebook`, `format=json` and parsed notebook content. With `content=0` on a directory, require `type=directory` and `content=null`. The missing path `foo/q.ipynb` returns 404. Timestamps come from the filesystem. Compare their format or set fixture modification times explicitly.

This scope needs JSON, token handling and filesystem access confined to the configured root. The test suite supplies the authenticated Tornado client and fixtures. The upstream license is BSD-3-Clause. [Handler](https://github.com/jupyter-server/jupyter_server/blob/ca88f7e002cb545bebec3c91ac1bb9bed955fe34/jupyter_server/services/contents/handlers.py) · [Reference tests](https://github.com/jupyter-server/jupyter_server/blob/ca88f7e002cb545bebec3c91ac1bb9bed955fe34/tests/services/contents/test_api.py) · [License](https://github.com/jupyter-server/jupyter_server/blob/ca88f7e002cb545bebec3c91ac1bb9bed955fe34/LICENSE)

```sh
prepare jupyter-server/jupyter_server ca88f7e002cb545bebec3c91ac1bb9bed955fe34 jupyter python3.11
(cd jupyter && .venv/bin/python -m pip install '.[test]' &&
 .venv/bin/python -m pytest -q tests/services/contents/test_api.py::test_get_nb_contents \
   tests/services/contents/test_api.py::test_get_dir_no_contents \
   tests/services/contents/test_api.py::test_get_contents_no_such_file)
```

### 3. Radicale 3.9.2

Serve an individual iCalendar resource from a seeded calendar collection. The upstream test creates `/calendar.ics/` with MKCALENDAR and uploads `event1.ics` with PUT. Seed the same resource before starting the Rust GET tests. `GET /calendar.ics/event1.ics` should return 200, a stable ETag, `text/calendar; charset=utf-8` and a VEVENT with `UID:event1`. Request a missing event in the same collection and compare the 404. Compare unfolded iCalendar properties and the ETag on repeated reads.

This milestone needs owned fixture storage, calendar serialization and ETags. Collection editing and synchronization can be scheduled separately. The handler is GPL-3.0-or-later. Preserve its terms and notices if reusing code. [Handler](https://github.com/Kozea/Radicale/blob/c21fa452214211a487536d963cd659b86dd752a5/radicale/app/get.py) · [Reference tests](https://github.com/Kozea/Radicale/blob/c21fa452214211a487536d963cd659b86dd752a5/radicale/tests/test_base.py) · [Fixture](https://github.com/Kozea/Radicale/blob/c21fa452214211a487536d963cd659b86dd752a5/radicale/tests/static/event1.ics) · [License](https://github.com/Kozea/Radicale/blob/c21fa452214211a487536d963cd659b86dd752a5/COPYING.md)

```sh
prepare Kozea/Radicale c21fa452214211a487536d963cd659b86dd752a5 radicale python3.11
(cd radicale && .venv/bin/python -m pip install '.[test]' &&
 .venv/bin/python -m pytest -q radicale/tests/test_base.py::TestBaseRequests::test_add_event \
   radicale/tests/test_base.py::TestBaseRequests::test_put_whole_calendar)
```

### 4. MapProxy 8.1.1

Implement WMS 1.1.1 service discovery with the upstream `layer.yaml` fixture. For `GET /service?SERVICE=WMS&VERSION=1.1.1&REQUEST=GetCapabilities`, expect 200 and `application/vnd.ogc.wms_xml`. Compare parsed XML version, service title, named layers and the GetMap online-resource URL using the same request host. For `REQUEST=invalid`, the observed response was HTTP 500 with media type `application/vnd.ogc.se_xml` and a ServiceException containing `unknown WMS request type 'invalid'`. The selected queries do not fetch tiles.

This milestone needs YAML configuration, namespace-aware XML and URL construction. The larger Python reference installation includes Pillow, pyproj, Shapely and lxml. MapProxy distributes its code under Apache-2.0 and lists bundled third-party materials separately. [Handler](https://github.com/mapproxy/mapproxy/blob/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/mapproxy/service/wms.py) · [Reference tests](https://github.com/mapproxy/mapproxy/blob/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/mapproxy/test/system/test_wms.py) · [Fixture](https://github.com/mapproxy/mapproxy/blob/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/mapproxy/test/system/fixture/layer.yaml) · [License](https://github.com/mapproxy/mapproxy/blob/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/LICENSE.txt) · [Third-party notices](https://github.com/mapproxy/mapproxy/blob/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/COPYING.txt)

```sh
prepare mapproxy/mapproxy f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57 mapproxy python3.12
(cd mapproxy && .venv/bin/python -m pip install . pytest WebTest &&
 .venv/bin/python -m pytest -q mapproxy/test/system/test_wms.py::TestWMS111::test_wms_capabilities \
   mapproxy/test/system/test_wms.py::TestWMS111::test_invalid_request_type)
```

<a id="次の移植候補"></a>

## 日本語

上表のクレートを実装しました。リンク先に起動手順があります。各節のシェルコマンドは原版を固定コミットから取得し、独立した仮想環境で公式テストを再現します。同じ入力をRust版にも与え、以下の項目を照合してください。2026年11月30日にmacOSで原版の公式テストを実行し、pypiserverは4件、Jupyter Serverはパラメーター違いを含む50件、RadicaleとMapProxyは各2件が通過しました。Jupyterのテストはループバックの一時ポートを使用します。

| 順位・用途 | 実装したAPIと比較条件 | 依存・採用理由 |
| --- | --- | --- |
| 1. pypiserver／パッケージ配布 | 空の `foo_bar-1.0.tar.gz` と `foo_bar-1.1.tar.gz` を配置。原版では `GET /simple/` が200で正規化名 `foo-bar/` を1件、`GET /simple/foo-bar/` が200で元のファイル名とSHA-256を含むリンクを2件返した。フォールバック無効時の `GET /simple/absent/` は404。 | ローカルディレクトリだけで再現可能。Rust側では名前の正規化、HTMLエスケープ、ハッシュ計算を実装する。原版はzlib/libpng、同梱のBottleはMIT。 |
| 2. Jupyter Server／ノートブック閲覧 | トークン認証付きの `GET /api/contents/{path}`。ノートブックで `content=1` を指定し、名前、パス、種類、JSON本文を照合。ディレクトリの `content=0` では本文がnull、存在しない `foo/q.ipynb` は404。 | JSON中心で比較しやすい。指定ディレクトリ内の読み取り、トークン、ファイル時刻の扱いが必要。BSD-3-Clause。 |
| 3. Radicale／予定の取得 | カレンダーに `event1.ics` を登録し、`GET /calendar.ics/event1.ics` の200、MIME型、VEVENTのUID、繰り返し取得時のETagを照合。同じカレンダーの存在しない予定は404。 | テスト用カレンダー、iCalendarの行折り返し、ETagを扱う。原版テストはMKCALENDARとPUTで初期化する。ハンドラーはGPL-3.0-or-later。 |
| 4. MapProxy／地図レイヤーの検索 | `GET /service` にWMS 1.1.1の `GetCapabilities` を指定。200、MIME型、XML内のサービス名、レイヤー名、GetMap用URLを照合。`REQUEST=invalid` の実測値は500で、`application/vnd.ogc.se_xml` のXML本文に不明な操作名が入る。 | タイル配信を起動せず、ローカルのYAMLで比較可能。名前空間付きXMLとURL生成を扱う。原版には地理情報ライブラリが必要。Apache-2.0、同梱素材は別途表示あり。 |
