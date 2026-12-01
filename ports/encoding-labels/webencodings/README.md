# webencodings-label

[English](#english) · [日本語](#日本語)

## English

Resolve WHATWG encoding labels. The reference is `webencodings.lookup`. Trims ASCII whitespace and resolves labels case-insensitively to canonical encoding names. Unknown labels return null.

From the workspace root

```sh
cargo run --locked -p webencodings-label
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"label":" latin1 "}' \
  http://127.0.0.1:8253/label
```

Example response

```json
"windows-1252"
```

Use `BIND_ADDR` to set the listen address or call `webencodings_label::label` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port webencodings-label` to check this endpoint against Python.

[webencodings 0.6.1](https://pypi.org/project/webencodings/0.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

WHATWGの文字コードラベルを解決。Python原版の `webencodings.lookup` に対応します。前後のASCII空白を除去し、大小文字を区別せず標準名を返します。不明なラベルはnullです。

ワークスペースのルートで起動

```sh
cargo run --locked -p webencodings-label
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"label":" latin1 "}' \
  http://127.0.0.1:8253/label
```

応答例

```json
"windows-1252"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `webencodings_label::label` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port webencodings-label` を付けると単体で検証できます。

[webencodings 0.6.1](https://pypi.org/project/webencodings/0.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
