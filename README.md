# Python APIs in Rust

[English](#english) · [日本語](#日本語)

## English

A collection of Rust ports of open-source HTTP APIs originally written in Python. Each port runs independently and includes tests that compare its behavior with the upstream API.

### Available ports

| Use case | Upstream | Implemented scope | Rust port and usage | License |
| --- | --- | --- | --- | --- |
| Task management | [Flask-RESTful 0.3.10](https://github.com/flask-restful/flask-restful/blob/88cce53a8cd65830bf1815185a42ba24e5db78c6/examples/todo.py) | List, fetch, create, update and delete tasks in the official ToDo example | [todo-api](ports/task-management/todo/) | BSD-3-Clause |
| HTTP diagnostics | [httpbin 0.10.4](https://github.com/psf/httpbin/blob/f7b02ae1c6f760a26d08e0e080097e6c9b2cc923/httpbin/core.py) | Inspect IP and User-Agent, generate a UUID v4 and serve robots.txt | [httpbin-inspect](ports/http-diagnostics/httpbin/) | MIT or ISC |
| SQLite data publishing | [Datasette 0.65.1](https://github.com/simonw/datasette/tree/b9bcd6b6aefe77539abf10c073c1f6666f464e01) | Export ordinary tables as an array of row objects or first-column values | [datasette-rows](ports/data-publishing/datasette/) | Apache-2.0 |
| QR code generation | [qrgen-api 0.1.0](https://github.com/sen-ltd/qrgen-api/tree/a64b71cd5d5334b5101978818015820cf24af20d) | Generate PNG or SVG via GET or POST with configurable colors, border and error correction | [qrgen-api-rs](ports/qr-generation/qrgen/) | MIT |
| Text conversion | [mini-tools](https://github.com/wminno/mini-tools/blob/c2880774572dd8056e394795a2bf595afc9c875b/server.py) | Create URL slugs, calculate four digests, and encode or decode Base64 | [mini-text-tools](ports/text-processing/mini-tools/) | MIT |
| Music libraries | [beets](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/docs/plugins/web.rst) | List and fetch tracks; count tracks and albums in a beets SQLite library. | [beets-library](ports/music-library/beets/) | MIT |
| Image resizing | [thumbor](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/docs/usage.md) | Fit local PNGs inside a bounding box, preserving aspect ratio. | [thumbor-fit](ports/image-resizing/thumbor/) | MIT |
| Scheduled job monitoring | [healthchecks](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/hc/api/tests/test_list_checks.py) | List a project’s read-only checks by tag or slug. | [healthchecks-list](ports/job-monitoring/healthchecks/) | BSD-3-Clause |
| Fitness catalogs | [wger](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/wger/exercises/api/views.py) | List exercise categories and equipment with offset pagination. | [wger-catalog](ports/fitness-catalog/wger/) | AGPL-3.0-or-later |
| Release tracking | [anitya](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/anitya/api_v2.py) | Page and filter release project records with version histories. | [anitya-projects](ports/release-tracking/anitya/) | GPL-2.0-or-later |
| Package distribution | [pypiserver 2.4.3](https://github.com/pypiserver/pypiserver/tree/14d1e994dc4160ffb1cd36191a72dc5005cb9aef) | Browse a local Python package index and download distributions with SHA-256 links | [pypiserver-index](ports/package-index/pypiserver/) | Zlib |
| Notebook browsing | [Jupyter Server 2.21.1](https://github.com/jupyter-server/jupyter_server/tree/ca88f7e002cb545bebec3c91ac1bb9bed955fe34/jupyter_server/services/contents) | Read nbformat 4 notebooks and directory metadata with token authentication | [jupyter-contents](ports/notebook-files/jupyter-server/) | BSD-3-Clause |
| Calendar events | [Radicale 3.9.2](https://github.com/Kozea/Radicale/tree/c21fa452214211a487536d963cd659b86dd752a5/radicale/app) | Read individual iCalendar resources with stable ETags | [radicale-events](ports/calendar-sync/radicale/) | GPL-3.0-or-later |
| Map layer discovery | [MapProxy 8.1.1](https://github.com/mapproxy/mapproxy/tree/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/mapproxy/service) | Serve WMS 1.1.1 discovery XML from a MapProxy YAML configuration | [mapproxy-capabilities](ports/map-services/mapproxy/) | Apache-2.0 |

### Quick start

Install stable Rust and Cargo, then start the SQLite example. All fourteen servers listen on loopback by default. Set `BIND_ADDR` to choose another address.

```sh
git clone https://github.com/hiraba/api-python2rust.git
cd api-python2rust
cargo run --locked -p datasette-rows
```

In a second terminal, request the sample books table.

```sh
curl 'http://127.0.0.1:8002/data/books.json?_shape=array'
```

```json
[{"id":1,"title":"Rust"},{"id":2,"title":"Python"}]
```

| Start a server | Try a request |
| --- | --- |
| `cargo run --locked -p todo-api` | `curl http://127.0.0.1:8000/todos` |
| `cargo run --locked -p httpbin-inspect` | `curl -A 'my-client/1.0' http://127.0.0.1:8001/user-agent` |
| `cargo run --locked -p datasette-rows` | `curl 'http://127.0.0.1:8002/data/books.json?_shape=arrayfirst'` |
| `cargo run --locked -p qrgen-api-rs` | `curl -o qr.png 'http://127.0.0.1:8003/qr?text=hello'` |
| `cargo run --locked -p mini-text-tools` | `curl 'http://127.0.0.1:8004/slug?text=Hello+World'` |
| `cargo run --locked -p beets-library` | `curl 'http://127.0.0.1:8005/stats'` |
| `cargo run --locked -p thumbor-fit` | `curl 'http://127.0.0.1:8006/unsafe/fit-in/120x80/demo.png' -o resized.png` |
| `cargo run --locked -p healthchecks-list` | `curl -H "X-Api-Key: $CHECKS_READ_KEY" 'http://127.0.0.1:8007/api/v1/checks/?tag=ops'` |
| `cargo run --locked -p wger-catalog` | `curl 'http://127.0.0.1:8008/api/v2/equipment/?limit=2'` |
| `cargo run --locked -p anitya-projects` | `curl 'http://127.0.0.1:8009/api/v2/projects/?items_per_page=2&page=1'` |

For Healthchecks, set the same 32-character `CHECKS_READ_KEY` in both terminals. The per-port READMEs describe how to load your own data.

### Package, notebook, calendar and map examples

The four port READMEs above include launch commands and sample requests. The [reference fixtures](docs/next-ports.md) document the pinned upstream sources and how to reproduce their own tests.

### Verification

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

Run the HTTP comparisons with Python 3.11 after building the workspace. These commands are for macOS and Linux. Each test server uses an available loopback port.

```sh
python3.11 -m venv .venv-todo
.venv-todo/bin/pip install -r ports/task-management/todo/tests/requirements.txt
.venv-todo/bin/python ports/task-management/todo/tests/compare.py

python3.11 -m venv .venv-ports
.venv-ports/bin/pip install -r tests/requirements.txt
.venv-ports/bin/python tests/compare_ports.py

python3.11 -m venv .venv-qr
.venv-qr/bin/pip install -r tests/requirements-qr.txt
.venv-qr/bin/python tests/compare_text_qr.py
```

For beets, Thumbor, Healthchecks, wger and Anitya, run the following from the repository root on Linux or macOS. The script requires Git and Python 3.13, fetches each pinned upstream, installs it in a temporary virtual environment and compares real responses.

```sh
for port in beets thumbor healthchecks wger anitya; do
  sh tests/run_catalog_comparison.sh "$port" || exit 1
done
```

Run the four file and discovery comparisons individually. Python 3.11 is required for pypiserver, Jupyter and Radicale, and Python 3.12 for MapProxy.

```sh
for port in pypiserver jupyter radicale mapproxy; do
  sh tests/run_catalog_comparison.sh "$port" || exit 1
done
```

### Contributing a port

Place the crate and its README under `ports/<use-case>/<project>/`. Register it in the Cargo workspace and in the catalog above. Document the upstream revision, supported endpoints, known differences and license in English and Japanese. Include a test that sends the same input to both implementations.

Shared tests and documentation use BSD-3-Clause. Each port ships its upstream license in its own directory. [Shared license](LICENSE)

## 日本語

Python 製オープンソースの HTTP API を用途別に選び、Rust で移植したコレクションです。各 API を単独で起動でき、Python 原版との比較テストを実行できます。

| 用途 | 移植元 | 実装した範囲 | Rust 版・使い方 | ライセンス |
| --- | --- | --- | --- | --- |
| タスク管理 | [Flask-RESTful 0.3.10](https://github.com/flask-restful/flask-restful/blob/88cce53a8cd65830bf1815185a42ba24e5db78c6/examples/todo.py) | 公式 ToDo サンプルの一覧・取得・登録・更新・削除 | [todo-api](ports/task-management/todo/) | BSD-3-Clause |
| HTTP 診断 | [httpbin 0.10.4](https://github.com/psf/httpbin/blob/f7b02ae1c6f760a26d08e0e080097e6c9b2cc923/httpbin/core.py) | IP・User-Agent の確認、UUID v4・robots.txt の応答 | [httpbin-inspect](ports/http-diagnostics/httpbin/) | MIT または ISC |
| SQLite データ配信 | [Datasette 0.65.1](https://github.com/simonw/datasette/tree/b9bcd6b6aefe77539abf10c073c1f6666f464e01) | SQLite の通常テーブルを JSON オブジェクト配列・先頭列の配列で取得 | [datasette-rows](ports/data-publishing/datasette/) | Apache-2.0 |
| QR コード生成 | [qrgen-api 0.1.0](https://github.com/sen-ltd/qrgen-api/tree/a64b71cd5d5334b5101978818015820cf24af20d) | GET・POST で PNG / SVG を生成、色・余白・誤り訂正を指定 | [qrgen-api-rs](ports/qr-generation/qrgen/) | MIT |
| 文字列変換 | [mini-tools](https://github.com/wminno/mini-tools/blob/c2880774572dd8056e394795a2bf595afc9c875b/server.py) | URL 用スラッグ、4種のハッシュ、Base64 の符号化・復号 | [mini-text-tools](ports/text-processing/mini-tools/) | MIT |
| 音楽ライブラリ | [beets](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/docs/plugins/web.rst) | beetsのSQLiteライブラリから曲の一覧・詳細と曲数・アルバム数を取得。 | [beets-library](ports/music-library/beets/) | MIT |
| 画像リサイズ | [thumbor](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/docs/usage.md) | ローカルPNGを縦横比を保ったまま指定サイズに収める。 | [thumbor-fit](ports/image-resizing/thumbor/) | MIT |
| 定期ジョブ監視 | [healthchecks](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/hc/api/tests/test_list_checks.py) | 読み取り専用キーで1プロジェクトの監視項目を取得し、タグ・スラッグで絞り込み。 | [healthchecks-list](ports/job-monitoring/healthchecks/) | BSD-3-Clause |
| 運動カタログ | [wger](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/wger/exercises/api/views.py) | 器具・種目カテゴリーの一覧とオフセットによるページ切り替え。 | [wger-catalog](ports/fitness-catalog/wger/) | AGPL-3.0-or-later |
| リリース追跡 | [anitya](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/anitya/api_v2.py) | 履歴を含むリリース情報をページ分割し、プロジェクト名・エコシステムで検索。 | [anitya-projects](ports/release-tracking/anitya/) | GPL-2.0-or-later |
| パッケージ配布 | [pypiserver 2.4.3](https://github.com/pypiserver/pypiserver/tree/14d1e994dc4160ffb1cd36191a72dc5005cb9aef) | Pythonパッケージの一覧・SHA-256付き配布リンク・ファイル取得 | [pypiserver-index](ports/package-index/pypiserver/) | Zlib |
| ノートブック閲覧 | [Jupyter Server 2.21.1](https://github.com/jupyter-server/jupyter_server/tree/ca88f7e002cb545bebec3c91ac1bb9bed955fe34/jupyter_server/services/contents) | トークン認証付きでノートブックの本文・ディレクトリ情報を取得 | [jupyter-contents](ports/notebook-files/jupyter-server/) | BSD-3-Clause |
| カレンダーの予定 | [Radicale 3.9.2](https://github.com/Kozea/Radicale/tree/c21fa452214211a487536d963cd659b86dd752a5/radicale/app) | iCalendar形式の予定とETagを取得 | [radicale-events](ports/calendar-sync/radicale/) | GPL-3.0-or-later |
| 地図レイヤー検索 | [MapProxy 8.1.1](https://github.com/mapproxy/mapproxy/tree/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/mapproxy/service) | MapProxyのYAML設定からWMS 1.1.1のレイヤー一覧を配信 | [mapproxy-capabilities](ports/map-services/mapproxy/) | Apache-2.0 |

### 試す

Rust stable と Cargo を用意し、使いたいサーバーをひとつ選びます。各サーバーは既定でループバックにバインドします。待受先は環境変数 `BIND_ADDR` で設定できます。

```sh
git clone https://github.com/hiraba/api-python2rust.git
cd api-python2rust
cargo run --locked -p datasette-rows
```

別のターミナルから、組み込みサンプルの本の一覧を取得できます。

```sh
curl 'http://127.0.0.1:8002/data/books.json?_shape=array'
```

```json
[{"id":1,"title":"Rust"},{"id":2,"title":"Python"}]
```

| 起動コマンド | 最初に試すリクエスト |
| --- | --- |
| `cargo run --locked -p todo-api` | `curl http://127.0.0.1:8000/todos` |
| `cargo run --locked -p httpbin-inspect` | `curl -A 'my-client/1.0' http://127.0.0.1:8001/user-agent` |
| `cargo run --locked -p datasette-rows` | `curl 'http://127.0.0.1:8002/data/books.json?_shape=arrayfirst'` |
| `cargo run --locked -p qrgen-api-rs` | `curl -o qr.png 'http://127.0.0.1:8003/qr?text=hello'` |
| `cargo run --locked -p mini-text-tools` | `curl 'http://127.0.0.1:8004/slug?text=Hello+World'` |
| `cargo run --locked -p beets-library` | `curl 'http://127.0.0.1:8005/stats'` |
| `cargo run --locked -p thumbor-fit` | `curl 'http://127.0.0.1:8006/unsafe/fit-in/120x80/demo.png' -o resized.png` |
| `cargo run --locked -p healthchecks-list` | `curl -H "X-Api-Key: $CHECKS_READ_KEY" 'http://127.0.0.1:8007/api/v1/checks/?tag=ops'` |
| `cargo run --locked -p wger-catalog` | `curl 'http://127.0.0.1:8008/api/v2/equipment/?limit=2'` |
| `cargo run --locked -p anitya-projects` | `curl 'http://127.0.0.1:8009/api/v2/projects/?items_per_page=2&page=1'` |

Healthchecksを試す場合は両方のターミナルで同じ32文字の `CHECKS_READ_KEY` を設定してください。各READMEに自分のデータの読み込み方を記載しています。

### パッケージ・ノートブック・予定・地図の起動例

上表の各Rust版のREADMEに起動コマンドとリクエスト例があります。[原版の固定リビジョンと比較用データ](docs/next-ports.md#日本語)から、Python版の公式テストも再現できます。

### 検証

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

Python 原版との HTTP 比較は Python 3.11 で実行できます。以下は macOS / Linux 用の手順です。互換テストはループバックの空きポートを使用します。

```sh
python3.11 -m venv .venv-todo
.venv-todo/bin/pip install -r ports/task-management/todo/tests/requirements.txt
.venv-todo/bin/python ports/task-management/todo/tests/compare.py

python3.11 -m venv .venv-ports
.venv-ports/bin/pip install -r tests/requirements.txt
.venv-ports/bin/python tests/compare_ports.py

python3.11 -m venv .venv-qr
.venv-qr/bin/pip install -r tests/requirements-qr.txt
.venv-qr/bin/python tests/compare_text_qr.py
```

beets・Thumbor・Healthchecks・wger・AnityaはLinuxまたはmacOSで、リポジトリのルートから以下を実行します。GitとPython 3.13が必要です。各原版を固定コミットで取得して一時環境にインストールし、実際の応答を比較します。

```sh
for port in beets thumbor healthchecks wger anitya; do
  sh tests/run_catalog_comparison.sh "$port" || exit 1
done
```

次の4件の比較には、pypiserver・Jupyter・RadicaleはPython 3.11、MapProxyはPython 3.12を使います。

```sh
for port in pypiserver jupyter radicale mapproxy; do
  sh tests/run_catalog_comparison.sh "$port" || exit 1
done
```

### 移植を追加する

`ports/<用途>/<プロジェクト>/` の下にクレートと README を置き、ルートの Cargo workspace と上の一覧に登録してください。README には原版の固定リビジョン、対象エンドポイント、既知の差分、ライセンスを英語と日本語で記載し、同じ入力で原版と結果を比較できるテストを添えてください。

共通のテスト・文書には [BSD-3-Clause](LICENSE) を適用します。各移植は表に示したライセンスで配布し、原版のライセンス文を各ディレクトリに収録しています。
