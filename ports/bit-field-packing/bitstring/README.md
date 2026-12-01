# bitstring-pack

[English](#english) · [日本語](#日本語)

## English

Pack signed and unsigned integer bit fields. The reference is `bitstring.pack`. Accepts ordered (signed, width, value) triples with widths 1–63. Packs most-significant bit first and pads the last byte on the right with zeroes.

From the workspace root

```sh
cargo run --locked -p bitstring-pack
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"fields":[[false,3,5],[true,5,-3]]}' \
  http://127.0.0.1:8213/pack-fields
```

Example response

```json
[189]
```

Use `BIND_ADDR` to set the listen address or call `bitstring_pack::pack_fields` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port bitstring-pack` to check this endpoint against Python.

[bitstring 5.0.0](https://pypi.org/project/bitstring/5.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

符号付き・符号なしの整数ビットフィールドを詰める。Python原版の `bitstring.pack` に対応します。符号の有無・幅・値の組を順番に上位ビットから詰めます。幅は1〜63ビット、最後のバイトの余りは0で埋めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p bitstring-pack
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"fields":[[false,3,5],[true,5,-3]]}' \
  http://127.0.0.1:8213/pack-fields
```

応答例

```json
[189]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bitstring_pack::pack_fields` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port bitstring-pack` を付けると単体で検証できます。

[bitstring 5.0.0](https://pypi.org/project/bitstring/5.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
