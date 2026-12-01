# roman-numerals

[English](#english) · [日本語](#日本語)

## English

Write Roman numerals. The reference is `roman.toRoman`. Supports integers from 0 to 4999, using N for zero and standard subtractive notation.

From the workspace root

```sh
cargo run --locked -p roman-numerals
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"number":1994}' \
  http://127.0.0.1:8392/numerals
```

Example response

```json
"MCMXCIV"
```

Use `BIND_ADDR` to set the listen address or call `roman_numerals::numerals` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port roman-numerals` to check this endpoint against Python.

[roman 5.2](https://pypi.org/project/roman/5.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ローマ数字を生成。Python原版の `roman.toRoman` に対応します。0〜4999を対象とし、ゼロはN、その他は減算表記を用います。

ワークスペースのルートで起動

```sh
cargo run --locked -p roman-numerals
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"number":1994}' \
  http://127.0.0.1:8392/numerals
```

応答例

```json
"MCMXCIV"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `roman_numerals::numerals` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port roman-numerals` を付けると単体で検証できます。

[roman 5.2](https://pypi.org/project/roman/5.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
