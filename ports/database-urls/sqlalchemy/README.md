# sqlalchemy-url

[English](#english) · [日本語](#日本語)

## English

Render connection URLs with percent encoding and password masking. `sqlalchemy.engine.URL.render_as_string` is the Python reference. Build URLs from separate fields. The optional query dictionary accepts strings or arrays of strings; keys are sorted. Passwords are masked by default. Ports are unsigned 16-bit numbers. Rendering is local and does not connect to a database.

From the workspace root

```sh
cargo run --locked -p sqlalchemy-url
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"drivername":"postgresql","username":"demo","host":"::1","port":5432,"database":"my db"}' \
  http://127.0.0.1:8033/render-as-string
```

Example response

```json
"postgresql://demo@[::1]:5432/my db"
```

Use `BIND_ADDR` to change the listener or call `sqlalchemy_url::render_as_string` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port sqlalchemy-url`.

[SQLAlchemy 2.1.9](https://pypi.org/project/SQLAlchemy/2.1.9/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

接続URLの生成・エンコード・パスワードのマスク。`sqlalchemy.engine.URL.render_as_string` を移植しました。接続URLを各フィールドから組み立てます。queryの値には文字列またはその配列を指定でき、キーはソートします。パスワードは既定でマスクし、ポートは16ビット非負整数です。DBへの接続は行いません。

ワークスペースのルートから起動

```sh
cargo run --locked -p sqlalchemy-url
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"drivername":"postgresql","username":"demo","host":"::1","port":5432,"database":"my db"}' \
  http://127.0.0.1:8033/render-as-string
```

応答例

```json
"postgresql://demo@[::1]:5432/my db"
```

待受先は `BIND_ADDR` で変更できます。Rustからは `sqlalchemy_url::render_as_string` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port sqlalchemy-url` で選択できます。

[SQLAlchemy 2.1.9](https://pypi.org/project/SQLAlchemy/2.1.9/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
