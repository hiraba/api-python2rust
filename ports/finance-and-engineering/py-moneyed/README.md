# py-moneyed-minor-units

[English](#english) · [日本語](#日本語)

## English

Convert decimal money to minor units. The reference is `moneyed.Money.get_amount_in_sub_unit`. Accepts plain signed decimals in USD, EUR, GBP, CHF, JPY, KRW, KWD or BHD. Fractional minor units truncate toward zero.

From the workspace root

```sh
cargo run --locked -p py-moneyed-minor-units
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"amount":"-3.219","currency":"USD"}' \
  http://127.0.0.1:8405/minor-units
```

Example response

```json
-321
```

Use `BIND_ADDR` to set the listen address or call `py_moneyed_minor_units::minor_units` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port py-moneyed-minor-units` to check this endpoint against Python.

[py-moneyed 3.0](https://pypi.org/project/py-moneyed/3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

金額を通貨の最小単位に変換。Python原版の `moneyed.Money.get_amount_in_sub_unit` に対応します。8通貨の符号付き十進文字列を扱い、最小単位未満はゼロ方向に切り捨てます。

ワークスペースのルートで起動

```sh
cargo run --locked -p py-moneyed-minor-units
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"amount":"-3.219","currency":"USD"}' \
  http://127.0.0.1:8405/minor-units
```

応答例

```json
-321
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `py_moneyed_minor_units::minor_units` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port py-moneyed-minor-units` を付けると単体で検証できます。

[py-moneyed 3.0](https://pypi.org/project/py-moneyed/3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
