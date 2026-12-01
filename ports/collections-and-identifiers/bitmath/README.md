# bitmath-unit-conversion

[English](#english) · [日本語](#日本語)

## English

Convert digital storage quantities. The reference is `bitmath.Bitmath conversion methods`. Converts between bits, bytes, kB, MB, GB, KiB, MiB and GiB, preserving fractional quantities.

From the workspace root

```sh
cargo run --locked -p bitmath-unit-conversion
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"KiB","target":"kB","values":[1,1.5,10]}' \
  http://127.0.0.1:8389/unit-conversion
```

Example response

```json
[1.024,1.536,10.24]
```

Use `BIND_ADDR` to set the listen address or call `bitmath_unit_conversion::unit_conversion` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port bitmath-unit-conversion` to check this endpoint against Python.

[bitmath 2.1.1](https://pypi.org/project/bitmath/2.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

データ容量の単位を換算。Python原版の `bitmath.Bitmath conversion methods` に対応します。ビット、バイト、SI・IECのキロ・メガ・ギガ単位について小数を保持して換算します。

ワークスペースのルートで起動

```sh
cargo run --locked -p bitmath-unit-conversion
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"KiB","target":"kB","values":[1,1.5,10]}' \
  http://127.0.0.1:8389/unit-conversion
```

応答例

```json
[1.024,1.536,10.24]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bitmath_unit_conversion::unit_conversion` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port bitmath-unit-conversion` を付けると単体で検証できます。

[bitmath 2.1.1](https://pypi.org/project/bitmath/2.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
