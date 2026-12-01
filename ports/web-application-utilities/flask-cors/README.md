# flask-cors-origin-match

[English](#english) · [日本語](#日本語)

## English

Match an explicit CORS origin. The reference is `flask_cors.core.get_cors_origins`. Matches literal ASCII HTTP(S) origins and the wildcard against a supplied request origin. Returns the allowed header values or null.

From the workspace root

```sh
cargo run --locked -p flask-cors-origin-match
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"allowed":["https://example.org"],"origin":"https://EXAMPLE.org","send_wildcard":false}' \
  http://127.0.0.1:8369/origin-match
```

Example response

```json
["https://EXAMPLE.org"]
```

Use `BIND_ADDR` to set the listen address or call `flask_cors_origin_match::origin_match` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port flask-cors-origin-match` to check this endpoint against Python.

[flask-cors 6.0.5](https://pypi.org/project/flask-cors/6.0.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CORSの許可オリジンを照合。Python原版の `flask_cors.core.get_cors_origins` に対応します。HTTP(S)のASCIIオリジンまたはワイルドカードを入力し、リクエストに対して許可する値またはnullを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p flask-cors-origin-match
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"allowed":["https://example.org"],"origin":"https://EXAMPLE.org","send_wildcard":false}' \
  http://127.0.0.1:8369/origin-match
```

応答例

```json
["https://EXAMPLE.org"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `flask_cors_origin_match::origin_match` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port flask-cors-origin-match` を付けると単体で検証できます。

[flask-cors 6.0.5](https://pypi.org/project/flask-cors/6.0.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
