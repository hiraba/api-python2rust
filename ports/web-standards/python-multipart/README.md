# python-multipart-header-options

[English](#english) · [日本語](#日本語)

## English

Parse MIME header parameters. The reference is `python_multipart.multipart.parse_options_header`. Handles ASCII media types and semicolon-separated token or quoted parameters, including quoted semicolons.

From the workspace root

```sh
cargo run --locked -p python-multipart-header-options
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"header":"text/plain; charset=\"UTF-8\"; x=\"a;b\""}' \
  http://127.0.0.1:8311/header-options
```

Example response

```json
["text/plain",{"charset":"UTF-8","x":"a;b"}]
```

Use `BIND_ADDR` to set the listen address or call `python_multipart_header_options::header_options` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port python-multipart-header-options` to check this endpoint against Python.

[python-multipart 0.0.34](https://pypi.org/project/python-multipart/0.0.34/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

MIMEヘッダーのパラメーターを解析。Python原版の `python_multipart.multipart.parse_options_header` に対応します。ASCIIのメディアタイプ、トークン、引用符付きパラメーターに対応し、引用されたセミコロンを保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p python-multipart-header-options
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"header":"text/plain; charset=\"UTF-8\"; x=\"a;b\""}' \
  http://127.0.0.1:8311/header-options
```

応答例

```json
["text/plain",{"charset":"UTF-8","x":"a;b"}]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `python_multipart_header_options::header_options` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port python-multipart-header-options` を付けると単体で検証できます。

[python-multipart 0.0.34](https://pypi.org/project/python-multipart/0.0.34/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
