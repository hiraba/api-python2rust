# pyasn1-der-oid

[English](#english) · [日本語](#日本語)

## English

Encode an ASN.1 object identifier in DER. The reference is `pyasn1.codec.der.encoder.encode`. Accepts numeric arcs up to unsigned 64-bit values and applies DER tag and length encoding.

From the workspace root

```sh
cargo run --locked -p pyasn1-der-oid
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"arcs":[1,2,840,113549]}' \
  http://127.0.0.1:8260/der-oid
```

Example response

```json
[6,6,42,134,72,134,247,13]
```

Use `BIND_ADDR` to set the listen address or call `pyasn1_der_oid::der_oid` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port pyasn1-der-oid` to check this endpoint against Python.

[pyasn1 0.6.5](https://pypi.org/project/pyasn1/0.6.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ASN.1オブジェクト識別子をDERに符号化。Python原版の `pyasn1.codec.der.encoder.encode` に対応します。符号なし64ビットの各アークを受け取り、DERのタグと長さを付けます。

ワークスペースのルートで起動

```sh
cargo run --locked -p pyasn1-der-oid
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"arcs":[1,2,840,113549]}' \
  http://127.0.0.1:8260/der-oid
```

応答例

```json
[6,6,42,134,72,134,247,13]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pyasn1_der_oid::der_oid` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port pyasn1-der-oid` を付けると単体で検証できます。

[pyasn1 0.6.5](https://pypi.org/project/pyasn1/0.6.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
