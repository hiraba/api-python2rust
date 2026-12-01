# construct-prefixed-strings

[English](#english) · [日本語](#日本語)

## English

Encode a length-prefixed UTF-8 string array. The reference is `construct.PrefixedArray`. Uses unsigned LEB128 for the item count and for each byte length.

From the workspace root

```sh
cargo run --locked -p construct-prefixed-strings
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"strings":["ab","雪"]}' \
  http://127.0.0.1:8259/prefixed-strings
```

Example response

```json
[2,2,97,98,3,233,155,170]
```

Use `BIND_ADDR` to set the listen address or call `construct_prefixed_strings::prefixed_strings` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port construct-prefixed-strings` to check this endpoint against Python.

[construct 2.10.70](https://pypi.org/project/construct/2.10.70/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

長さ付きUTF-8文字列配列を符号化。Python原版の `construct.PrefixedArray` に対応します。要素数と各文字列のバイト数に符号なしLEB128を使います。

ワークスペースのルートで起動

```sh
cargo run --locked -p construct-prefixed-strings
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"strings":["ab","雪"]}' \
  http://127.0.0.1:8259/prefixed-strings
```

応答例

```json
[2,2,97,98,3,233,155,170]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `construct_prefixed_strings::prefixed_strings` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port construct-prefixed-strings` を付けると単体で検証できます。

[construct 2.10.70](https://pypi.org/project/construct/2.10.70/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
