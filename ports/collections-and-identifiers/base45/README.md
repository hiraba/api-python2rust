# base45-encode

[English](#english) · [日本語](#日本語)

## English

Encode bytes in Base45. The reference is `base45.b45encode`. Encodes two-byte groups and a possible trailing byte using the RFC 9285 alphabet.

From the workspace root

```sh
cargo run --locked -p base45-encode
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[65,66,67]}' \
  http://127.0.0.1:8393/encode
```

Example response

```json
"BB8M1"
```

Use `BIND_ADDR` to set the listen address or call `base45_encode::encode` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port base45-encode` to check this endpoint against Python.

[base45 0.4.4](https://pypi.org/project/base45/0.4.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

バイト列をBase45に符号化。Python原版の `base45.b45encode` に対応します。RFC 9285のアルファベットを用い、2バイト組と末尾の1バイトを処理します。

ワークスペースのルートで起動

```sh
cargo run --locked -p base45-encode
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[65,66,67]}' \
  http://127.0.0.1:8393/encode
```

応答例

```json
"BB8M1"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `base45_encode::encode` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port base45-encode` を付けると単体で検証できます。

[base45 0.4.4](https://pypi.org/project/base45/0.4.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
