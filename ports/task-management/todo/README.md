# Flask-RESTful ToDo API for Rust

[English](#english) · [日本語](#日本語)

## English

An axum port of the official Flask-RESTful ToDo example. The server runs standalone. The package includes the original Python example and tests that compare HTTP responses.

### Start the server and create a task

With stable Rust and Cargo installed, run this from the repository root or this directory.

```sh
cargo run --locked -p todo-api
```

Create a task in another terminal.

```sh
curl -i http://127.0.0.1:8000/todos \
  -H 'Content-Type: application/json' \
  -d '{"task":"Read the report"}'
```

On a fresh server, the response is `201 Created` with `Location: /todos/todo4` and the body `{"task":"Read the report"}`. Use the returned location to retrieve the task.

```sh
curl http://127.0.0.1:8000/todos/todo4
```

### HTTP operations

| Method | Path | Operation | Successful response |
| --- | --- | --- | --- |
| GET | `/todos` | List tasks | 200, JSON object keyed by ID |
| POST | `/todos` | Create with an automatic ID | 201, task and Location header |
| GET | `/todos/{id}` | Fetch one task | 200, task |
| PUT | `/todos/{id}` | Create or replace by ID | 201, task |
| DELETE | `/todos/{id}` | Delete one task | 204, empty body |

Both paths support HEAD and OPTIONS. Fetching or deleting an unknown ID returns 404. An unsupported method returns 405.

For writes, send a JSON object such as `{"task":"Read the report"}`. The service also accepts URL-encoded forms, multipart text fields and query parameters. The lookup order is JSON, query, then form. A missing value becomes `null`. An empty string stays empty. Numbers and booleans become strings, and an array supplies its first element.

#### Compatibility details

- **Automatic IDs.** After a deletion or a PUT with a custom ID, the upstream example can overwrite a task on POST. Rust starts at the same candidate and takes the next available ID. Allocation and insertion share a write lock. Deleted IDs may be reused.
- **Input errors.** JSON requests require an object. An object-valued task or an array whose first element is an object or array returns 400. The POST and PUT body limit is 2 MiB. Larger bodies return 413. Rejected writes preserve the stored data.
- **Responses.** POST includes a Location header. The comparison suite checks JSON values and HTTP status. Formatting, key order and framework-specific error pages are outside its scope.

### Runtime and storage

The default address is `127.0.0.1:8000`. To change it, run `BIND_ADDR=127.0.0.1:9000 cargo run --locked -p todo-api`. Tasks live in memory and reset to the three initial records on restart. The API has no authentication. Any client that can connect can edit or delete the tasks.

### Development and verification

Run the Rust suite directly, with no Python setup or running server required.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

To compare against Python on macOS or Linux, run the following from this crate's directory. The script sends requests to the Flask test client and to a temporary Rust server on a free port, then stops the server.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r tests/requirements.txt
cargo build --locked
.venv/bin/python tests/compare.py
```

GitHub Actions runs Rust checks on Linux, macOS and Windows, plus the upstream comparisons and package build on Linux. When proposing changes, include the affected request, expected response and a regression test for any compatibility change.

### Source and license

The bundled reference is the original `examples/todo.py` from Flask-RESTful 0.3.10, copyright © 2013 Twilio, Inc., under BSD-3-Clause. [Pinned Python source](https://github.com/flask-restful/flask-restful/blob/88cce53a8cd65830bf1815185a42ba24e5db78c6/examples/todo.py) · [Bundled example](tests/reference/todo.py) · [License](LICENSE)

## 日本語

Python の Flask-RESTful 公式サンプルと同じリクエストを、Rust の axum で処理する小さな REST API です。移植元・Rust 実装・両者の HTTP 応答を比べるテストを同梱しています。サーバーは Rust 単体で起動できます。

### 起動して1件登録する

Rust の stable ツールチェーンと Cargo を用意し、リポジトリのルートまたはこのディレクトリで起動します。

```sh
cargo run --locked -p todo-api
```

別のターミナルから登録します。

```sh
curl -i http://127.0.0.1:8000/todos \
  -H 'Content-Type: application/json' \
  -d '{"task":"資料を読む"}'
```

初回は `201 Created`、`Location: /todos/todo4`、本文 `{"task":"資料を読む"}` が返ります。以降はレスポンスの `Location` で登録したタスクを取得できます。

```sh
curl http://127.0.0.1:8000/todos/todo4
```

### HTTP API

| メソッド | パス | 操作 | 成功時の応答 |
| --- | --- | --- | --- |
| GET | `/todos` | 一覧取得 | 200 と ID をキーにした JSON オブジェクト |
| POST | `/todos` | 自動採番で登録 | 201 とタスク、Location ヘッダー |
| GET | `/todos/{id}` | 1件取得 | 200 とタスク |
| PUT | `/todos/{id}` | 指定 ID に作成または置換 | 201 とタスク |
| DELETE | `/todos/{id}` | 1件削除 | 204、本文なし |

どちらのパスも HEAD と OPTIONS に対応します。存在しない ID の取得・削除は 404、許可していないメソッドは 405 です。

登録・更新には JSON オブジェクト `{"task":"本文"}` を推奨します。URL エンコードされたフォーム、multipart のテキストフィールド、クエリの `task` も受け付けます。複数の場所に値がある場合は JSON、クエリ、フォームの順です。省略時は `null`、空文字列は空文字列として保存します。原版との互換のため、数値と真偽値は文字列に変換し、配列は先頭の値を使います。

#### 原版との差分

- **採番**。原版は削除や任意 ID の PUT の後で、POST が既存タスクを上書きする場合があります。Rust 版は同じ候補から空き ID を探します。採番と登録は同じ書き込みロック内で行います。削除済み ID は再利用されることがあります。
- **入力エラー**。JSON 本文にはオブジェクトが必要です。task がオブジェクトの場合や、配列の先頭が配列・オブジェクトの場合は 400 を返します。POST・PUT の本文上限は 2 MiB で、超過時は 413 を返します。どちらのエラーでも保存内容は変わりません。
- **応答**。POST は Location ヘッダーを追加します。JSON の空白、キーの順序、フレームワーク固有のエラーページは比較対象外です。

### 実行環境とデータ

既定の待受先は `127.0.0.1:8000` です。変更する場合は `BIND_ADDR=127.0.0.1:9000 cargo run --locked -p todo-api` のように指定します。データはプロセス内のメモリに保持し、再起動すると初期の3件に戻ります。認証はなく、接続できるクライアントはすべてのタスクを更新・削除できます。

### 開発・検証

Rust のテストは Python のセットアップやサーバーの起動を必要としません。変更を送る前に以下を実行してください。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Python 原版との比較は、このディレクトリから以下の手順で実行できます（macOS / Linux）。比較スクリプトは原版を Flask のテストクライアントで呼び出し、一時的に空きポートで起動した Rust サーバーに同じリクエストを送ります。終了時にサーバーを停止します。

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r tests/requirements.txt
cargo build --locked
.venv/bin/python tests/compare.py
```

GitHub Actions は Linux・macOS・Windows の Rust テストと、Linux での原版比較およびパッケージのビルドを実行する構成です。変更を提案するときは、影響するリクエストと期待する応答を示し、互換動作の変更には回帰テストを添えてください。

### 出典・ライセンス

BSD-3-Clause。移植元は Flask-RESTful 0.3.10 の `examples/todo.py`（Copyright © 2013 Twilio, Inc.）です。比較用ファイルはコミット `88cce53a8cd65830bf1815185a42ba24e5db78c6` の原文を収録しています。[Python 原版](https://github.com/flask-restful/flask-restful/blob/88cce53a8cd65830bf1815185a42ba24e5db78c6/examples/todo.py) · [同梱した原版](tests/reference/todo.py) · [ライセンス全文](LICENSE)
