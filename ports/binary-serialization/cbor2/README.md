# cbor2-canonical-bytes

[English](#english) · [日本語](#日本語)

## English

Encode canonical CBOR bytes. The reference is `cbor2.dumps`. Encodes JSON nulls, booleans, 64-bit integers, UTF-8 strings, arrays and text-keyed maps using canonical key order.

From the workspace root

```sh
cargo run --locked -p cbor2-canonical-bytes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":{"z":[1,-25,true],"aa":null}}' \
  http://127.0.0.1:8257/canonical-bytes
```

Example response

```json
[162,97,122,131,1,56,24,245,98,97,97,246]
```

Use `BIND_ADDR` to set the listen address or call `cbor2_canonical_bytes::canonical_bytes` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port cbor2-canonical-bytes` to check this endpoint against Python.

[cbor2 5.9.0](https://pypi.org/project/cbor2/5.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

正規化CBORのバイト列を生成。Python原版の `cbor2.dumps` に対応します。null・真偽値・64ビット整数・文字列・配列・文字列キーのマップを正規順で符号化します。

ワークスペースのルートで起動

```sh
cargo run --locked -p cbor2-canonical-bytes
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":{"z":[1,-25,true],"aa":null}}' \
  http://127.0.0.1:8257/canonical-bytes
```

応答例

```json
[162,97,122,131,1,56,24,245,98,97,97,246]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `cbor2_canonical_bytes::canonical_bytes` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port cbor2-canonical-bytes` を付けると単体で検証できます。

[cbor2 5.9.0](https://pypi.org/project/cbor2/5.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
