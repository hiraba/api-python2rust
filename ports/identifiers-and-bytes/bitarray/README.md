# bitarray-integer-bits

[English](#english) · [日本語](#日本語)

## English

Render fixed-width integer bit arrays. The reference is `bitarray.util.int2ba`. Supports 1 to 64 bits, signed two's complement or unsigned input, and either bit endianness. Pass the integer as a decimal string.

From the workspace root

```sh
cargo run --locked -p bitarray-integer-bits
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"-3","length":8,"signed":true,"little":true}' \
  http://127.0.0.1:8322/integer-bits
```

Example response

```json
"10111111"
```

Use `BIND_ADDR` to set the listen address or call `bitarray_integer_bits::integer_bits` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port bitarray-integer-bits` to check this endpoint against Python.

[bitarray 3.12.4](https://pypi.org/project/bitarray/3.12.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

整数を固定長ビット列に変換。Python原版の `bitarray.util.int2ba` に対応します。10進文字列を入力し、1〜64ビットの符号付き・符号なし表現とビット順を選べます。

ワークスペースのルートで起動

```sh
cargo run --locked -p bitarray-integer-bits
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"-3","length":8,"signed":true,"little":true}' \
  http://127.0.0.1:8322/integer-bits
```

応答例

```json
"10111111"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bitarray_integer_bits::integer_bits` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port bitarray-integer-bits` を付けると単体で検証できます。

[bitarray 3.12.4](https://pypi.org/project/bitarray/3.12.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
