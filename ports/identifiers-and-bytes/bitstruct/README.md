# bitstruct-pack-unsigned

[English](#english) · [日本語](#日本語)

## English

Pack variable-width unsigned fields. The reference is `bitstruct.pack`. Packs 1–64 bit fields most significant bit first and zero-pads the final byte.

From the workspace root

```sh
cargo run --locked -p bitstruct-pack-unsigned
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"widths":[3,5,4],"values":[5,17,9]}' \
  http://127.0.0.1:8323/pack-unsigned
```

Example response

```json
[177,144]
```

Use `BIND_ADDR` to set the listen address or call `bitstruct_pack_unsigned::pack_unsigned` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port bitstruct-pack-unsigned` to check this endpoint against Python.

[bitstruct 8.24.0](https://pypi.org/project/bitstruct/8.24.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

異なる幅の整数フィールドをビット単位で格納。Python原版の `bitstruct.pack` に対応します。1〜64ビットを上位ビットから配置し、末尾はゼロで埋めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p bitstruct-pack-unsigned
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"widths":[3,5,4],"values":[5,17,9]}' \
  http://127.0.0.1:8323/pack-unsigned
```

応答例

```json
[177,144]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bitstruct_pack_unsigned::pack_unsigned` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port bitstruct-pack-unsigned` を付けると単体で検証できます。

[bitstruct 8.24.0](https://pypi.org/project/bitstruct/8.24.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
