# uvicorn-request-target

[English](#english) · [日本語](#日本語)

## English

Render an ASGI request target for access logs. The reference is `uvicorn.protocols.utils.get_path_with_query_string`. Decodes the raw path as Latin-1, attaches the ASCII query and escapes double quotes.

From the workspace root

```sh
cargo run --locked -p uvicorn-request-target
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"raw_path":[47,116,101,97],"query":"q=\"hot\""}' \
  http://127.0.0.1:8366/request-target
```

Example response

```json
"/tea?q=%22hot%22"
```

Use `BIND_ADDR` to set the listen address or call `uvicorn_request_target::request_target` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port uvicorn-request-target` to check this endpoint against Python.

[uvicorn 0.55.0](https://pypi.org/project/uvicorn/0.55.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ASGIのアクセスログ用ターゲットを生成。Python原版の `uvicorn.protocols.utils.get_path_with_query_string` に対応します。生パスをLatin-1で読み、ASCIIクエリを連結して二重引用符をエスケープします。

ワークスペースのルートで起動

```sh
cargo run --locked -p uvicorn-request-target
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"raw_path":[47,116,101,97],"query":"q=\"hot\""}' \
  http://127.0.0.1:8366/request-target
```

応答例

```json
"/tea?q=%22hot%22"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `uvicorn_request_target::request_target` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port uvicorn-request-target` を付けると単体で検証できます。

[uvicorn 0.55.0](https://pypi.org/project/uvicorn/0.55.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
