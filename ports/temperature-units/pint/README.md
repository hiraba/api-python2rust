# pint-temperature

[English](#english) · [日本語](#日本語)

## English

Convert absolute temperatures between units. The reference is `pint.Quantity.to`. Converts scalar kelvin, degree Celsius and degree Fahrenheit values using Pint’s K, degC and degF unit names.

From the workspace root

```sh
cargo run --locked -p pint-temperature
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":0,"source":"degC","target":"K"}' \
  http://127.0.0.1:8196/convert-temperature
```

Example response

```json
273.15
```

Use `BIND_ADDR` to set the listen address or call `pint_temperature::convert_temperature` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port pint-temperature` to check this endpoint against Python.

[Pint 0.26.2](https://pypi.org/project/Pint/0.26.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

絶対温度・摂氏・華氏を相互変換。Python原版の `pint.Quantity.to` に対応します。K・degC・degFの単位名を使い、温度のスカラー値を相互変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pint-temperature
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":0,"source":"degC","target":"K"}' \
  http://127.0.0.1:8196/convert-temperature
```

応答例

```json
273.15
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pint_temperature::convert_temperature` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port pint-temperature` を付けると単体で検証できます。

[Pint 0.26.2](https://pypi.org/project/Pint/0.26.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
