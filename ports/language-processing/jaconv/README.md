# jaconv-katakana

[English](#english) · [日本語](#日本語)

## English

Convert hiragana to katakana. The reference is `jaconv.hira2kata`. Converts hiragana letters and iteration marks, preserving caller-specified exceptions.

From the workspace root

```sh
cargo run --locked -p jaconv-katakana
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"おちゃとコーヒー","ignore":"と"}' \
  http://127.0.0.1:8398/katakana
```

Example response

```json
"オチャとコーヒー"
```

Use `BIND_ADDR` to set the listen address or call `jaconv_katakana::katakana` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port jaconv-katakana` to check this endpoint against Python.

[jaconv 0.5.0](https://pypi.org/project/jaconv/0.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ひらがなをカタカナに変換。Python原版の `jaconv.hira2kata` に対応します。ひらがなと繰り返し記号を変換し、指定した例外文字を保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p jaconv-katakana
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"おちゃとコーヒー","ignore":"と"}' \
  http://127.0.0.1:8398/katakana
```

応答例

```json
"オチャとコーヒー"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `jaconv_katakana::katakana` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port jaconv-katakana` を付けると単体で検証できます。

[jaconv 0.5.0](https://pypi.org/project/jaconv/0.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
