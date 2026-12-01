# charset-normalizer-byte-order-mark

[English](#english) · [日本語](#日本語)

## English

Identify Unicode byte order marks and encoding signatures. The reference is `charset_normalizer.utils.identify_sig_or_bom`. Returns the pinned upstream encoding name and matched bytes, including UTF-7 and GB18030 signatures.

From the workspace root

```sh
cargo run --locked -p charset-normalizer-byte-order-mark
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[255,254,0,0,97]}' \
  http://127.0.0.1:8321/byte-order-mark
```

Example response

```json
["utf_32",[255,254,0,0]]
```

Use `BIND_ADDR` to set the listen address or call `charset_normalizer_byte_order_mark::byte_order_mark` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port charset-normalizer-byte-order-mark` to check this endpoint against Python.

[charset-normalizer 3.5.3](https://pypi.org/project/charset-normalizer/3.5.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

バイト順マークを識別。Python原版の `charset_normalizer.utils.identify_sig_or_bom` に対応します。UTF-7とGB18030を含む原版の識別子を照合し、エンコーディング名と一致したバイト列を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p charset-normalizer-byte-order-mark
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[255,254,0,0,97]}' \
  http://127.0.0.1:8321/byte-order-mark
```

応答例

```json
["utf_32",[255,254,0,0]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `charset_normalizer_byte_order_mark::byte_order_mark` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port charset-normalizer-byte-order-mark` を付けると単体で検証できます。

[charset-normalizer 3.5.3](https://pypi.org/project/charset-normalizer/3.5.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
