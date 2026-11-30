# Python APIs in Rust

Python 製オープンソースの HTTP API を用途別に選び、Rust で移植したコレクションです。各 API を単独で起動でき、Python 原版との比較テストを実行できます。

| 用途 | 移植元 | 実装した範囲 | Rust 版・使い方 | ライセンス |
| --- | --- | --- | --- | --- |
| タスク管理 | [Flask-RESTful 0.3.10](https://github.com/flask-restful/flask-restful/blob/88cce53a8cd65830bf1815185a42ba24e5db78c6/examples/todo.py) | 公式 ToDo サンプルの一覧・取得・登録・更新・削除 | [todo-api](ports/task-management/todo/) | BSD-3-Clause |
| HTTP 診断 | [httpbin 0.10.4](https://github.com/psf/httpbin/blob/f7b02ae1c6f760a26d08e0e080097e6c9b2cc923/httpbin/core.py) | IP・User-Agent の確認、UUID v4・robots.txt の応答 | [httpbin-inspect](ports/http-diagnostics/httpbin/) | MIT または ISC |
| SQLite データ配信 | [Datasette 0.65.1](https://github.com/simonw/datasette/tree/b9bcd6b6aefe77539abf10c073c1f6666f464e01) | SQLite の通常テーブルを JSON オブジェクト配列・先頭列の配列で取得 | [datasette-rows](ports/data-publishing/datasette/) | Apache-2.0 |
| QR コード生成 | [qrgen-api 0.1.0](https://github.com/sen-ltd/qrgen-api/tree/a64b71cd5d5334b5101978818015820cf24af20d) | GET・POST で PNG / SVG を生成、色・余白・誤り訂正を指定 | [qrgen-api-rs](ports/qr-generation/qrgen/) | MIT |
| 文字列変換 | [mini-tools](https://github.com/wminno/mini-tools/blob/c2880774572dd8056e394795a2bf595afc9c875b/server.py) | URL 用スラッグ、4種のハッシュ、Base64 の符号化・復号 | [mini-text-tools](ports/text-processing/mini-tools/) | MIT |

## 試す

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

## 検証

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

## 移植を追加する

`ports/<用途>/<プロジェクト>/` の下にクレートと README を置き、ルートの Cargo workspace と上の一覧に登録してください。README には原版の固定リビジョン、対象エンドポイント、既知の差分、ライセンスを記載し、同じ入力で原版と結果を比較できるテストを添えてください。

共通のテスト・文書には [BSD-3-Clause](LICENSE) を適用します。各移植は表に示したライセンスで配布し、原版のライセンス文を各ディレクトリに収録しています。
