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

### Quick start

Install stable Rust and Cargo, then start the SQLite example. All five servers listen on loopback by default. Set `BIND_ADDR` to choose another address.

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

### Candidates for future ports

These five proposals link to the Python implementations, documentation or tests at the revisions reviewed. Start with **beets**. One small local library covers list, detail, counts and missing-item behavior.

| Upstream | Use case | Proposed first endpoints | How to compare with Python | Upstream code license |
| --- | --- | --- | --- | --- |
| [beets](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/docs/plugins/web.rst) | Music libraries | `GET /item/`, `/item/{id}`, `/stats` | Seed a library with two tracks and one album. Compare item IDs, titles, counts and the 404 for an unknown ID. | [MIT](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/LICENSE) |
| [Thumbor](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/docs/usage.md) | Image resizing | `GET /unsafe/fit-in/120x80/{image}` with a local image loader | Use landscape and portrait PNGs with colored corners. Compare decoded dimensions, aspect ratio and corner colors. | [MIT](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/LICENSE) |
| [Healthchecks](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/hc/api/tests/test_list_checks.py) | Scheduled job monitoring | `GET /api/v1/checks/` with a read-only key and tag filters | Adapt the upstream list tests using two tagged checks. Compare matching IDs, empty results and read-only field visibility. | [BSD-3-Clause](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/LICENSE) |
| [wger](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/wger/urls.py) | Fitness equipment catalog | `GET /api/v2/equipment/` and `/api/v2/exercisecategory/` | Create synthetic equipment and category records in Django. Compare IDs, names and pagination using the same fixtures. | [AGPL-3.0-or-later](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/LICENSE.txt) |
| [Anitya](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/anitya/api_v2.py) | Software release tracking | `GET /api/v2/projects/` with `page` and `items_per_page` | Seed three projects with fixed version strings. Request pages of two and compare project records and pagination metadata. | [GPL-2.0-or-later](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/pyproject.toml) |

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

### 次の移植候補

以下の5件は調査段階です。リンク先は確認したリビジョンのPython実装・公式資料・テストです。最初の候補は **beets** です。小さなローカルライブラリ1つで、一覧・詳細・件数・存在しないIDの振る舞いまで検証できます。

| 移植元 | 用途 | 最初に移植する範囲の案 | Python原版との比較案 | 原版コードのライセンス |
| --- | --- | --- | --- | --- |
| [beets](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/docs/plugins/web.rst) | 音楽ライブラリ | `GET /item/`、`/item/{id}`、`/stats` | 2曲・1アルバムのライブラリで、ID、曲名、件数、未知のIDに対する404を照合。 | [MIT](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/LICENSE) |
| [Thumbor](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/docs/usage.md) | 画像リサイズ | ローカル画像を使う `GET /unsafe/fit-in/120x80/{image}` | 四隅を色分けした横長・縦長PNGで、変換後の寸法、縦横比、四隅の色を照合。 | [MIT](https://github.com/thumbor/thumbor/blob/3c8f2c5515f126a397ec8987fd5c4a98421c96be/LICENSE) |
| [Healthchecks](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/hc/api/tests/test_list_checks.py) | 定期ジョブ監視 | 読み取り専用キーとタグ絞り込みを使う `GET /api/v1/checks/` | タグの異なる監視項目2件で、一致するID、該当なしの応答、読み取り専用時に表示される項目を照合。 | [BSD-3-Clause](https://github.com/healthchecks/healthchecks/blob/9fc1695a25d2dfca8ae6b2f1948f297c3b26e1ac/LICENSE) |
| [wger](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/wger/urls.py) | トレーニング器具カタログ | `GET /api/v2/equipment/` と `/api/v2/exercisecategory/` | Djangoに架空の器具・種目カテゴリを登録し、同じデータでID・名前・ページ分割を照合。 | [AGPL-3.0-or-later](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/LICENSE.txt) |
| [Anitya](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/anitya/api_v2.py) | ソフトウェアのリリース追跡 | `page`・`items_per_page` を指定する `GET /api/v2/projects/` | 既知のバージョンを持つ3件を登録し、1ページ2件でプロジェクト情報とページ情報を照合。 | [GPL-2.0-or-later](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/pyproject.toml) |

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

### 移植を追加する

`ports/<用途>/<プロジェクト>/` の下にクレートと README を置き、ルートの Cargo workspace と上の一覧に登録してください。README には原版の固定リビジョン、対象エンドポイント、既知の差分、ライセンスを英語と日本語で記載し、同じ入力で原版と結果を比較できるテストを添えてください。

共通のテスト・文書には [BSD-3-Clause](LICENSE) を適用します。各移植は表に示したライセンスで配布し、原版のライセンス文を各ディレクトリに収録しています。
