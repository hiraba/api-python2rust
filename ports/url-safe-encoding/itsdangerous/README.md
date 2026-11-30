# itsdangerous-base64

[English](#english) · [日本語](#日本語)

## English

Encode bytes as unpadded URL-safe Base64. The reference is `itsdangerous.encoding.base64_encode`. Returns just the encoded ASCII text for a byte array. Signing and verification belong to separate upstream APIs.

From the workspace root

```sh
cargo run --locked -p itsdangerous-base64
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[251,255,0,1]}' \
  http://127.0.0.1:8083/base64-encode
```

Example response

```json
"-_8AAQ"
```

Use `BIND_ADDR` to set the listen address or call `itsdangerous_base64::base64_encode` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port itsdangerous-base64` to check this endpoint against Python.

[itsdangerous 2.2.0](https://pypi.org/project/itsdangerous/2.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

バイト配列をパディングなしのURL-safe Base64に符号化。Python原版の `itsdangerous.encoding.base64_encode` に対応します。バイト配列の符号化結果をASCII文字列で返します。署名と検証は原版の別APIです。

ワークスペースのルートで起動

```sh
cargo run --locked -p itsdangerous-base64
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[251,255,0,1]}' \
  http://127.0.0.1:8083/base64-encode
```

応答例

```json
"-_8AAQ"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `itsdangerous_base64::base64_encode` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port itsdangerous-base64` を付けると単体で検証できます。

[itsdangerous 2.2.0](https://pypi.org/project/itsdangerous/2.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
