# jellyfish-soundex-code

[English](#english) · [日本語](#日本語)

## English

Encode English surnames with Soundex. The reference is `jellyfish.soundex`. Accepts ASCII letters and produces the four-character American Soundex code.

From the workspace root

```sh
cargo run --locked -p jellyfish-soundex-code
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"Robert"}' \
  http://127.0.0.1:8333/soundex-code
```

Example response

```json
"R163"
```

Use `BIND_ADDR` to set the listen address or call `jellyfish_soundex_code::soundex_code` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port jellyfish-soundex-code` to check this endpoint against Python.

[jellyfish 1.3.0](https://pypi.org/project/jellyfish/1.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

英語の姓をSoundexに変換。Python原版の `jellyfish.soundex` に対応します。ASCII英字の名前を4文字のAmerican Soundexコードに変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p jellyfish-soundex-code
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"Robert"}' \
  http://127.0.0.1:8333/soundex-code
```

応答例

```json
"R163"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `jellyfish_soundex_code::soundex_code` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port jellyfish-soundex-code` を付けると単体で検証できます。

[jellyfish 1.3.0](https://pypi.org/project/jellyfish/1.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
