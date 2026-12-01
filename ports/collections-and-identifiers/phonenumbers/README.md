# phonenumbers-e164

[English](#english) · [日本語](#日本語)

## English

Format structured phone numbers as E.164. The reference is `phonenumbers.format_number`. Accepts a nonzero calling code and national digits including significant leading zeros. Formats up to 15 digits without performing numbering-plan validation.

From the workspace root

```sh
cargo run --locked -p phonenumbers-e164
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"country":39,"national":"0212345678"}' \
  http://127.0.0.1:8391/e164
```

Example response

```json
"+390212345678"
```

Use `BIND_ADDR` to set the listen address or call `phonenumbers_e164::e164` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port phonenumbers-e164` to check this endpoint against Python.

[phonenumbers 9.0.44](https://pypi.org/project/phonenumbers/9.0.44/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

構造化した電話番号をE.164表記に変換。Python原版の `phonenumbers.format_number` に対応します。国番号と有意な先頭ゼロを含む国内番号を連結します。最大15桁で、国別採番規則の検証は対象外です。

ワークスペースのルートで起動

```sh
cargo run --locked -p phonenumbers-e164
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"country":39,"national":"0212345678"}' \
  http://127.0.0.1:8391/e164
```

応答例

```json
"+390212345678"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `phonenumbers_e164::e164` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port phonenumbers-e164` を付けると単体で検証できます。

[phonenumbers 9.0.44](https://pypi.org/project/phonenumbers/9.0.44/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
