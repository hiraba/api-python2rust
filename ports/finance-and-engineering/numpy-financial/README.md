# numpy-financial-net-present-value

[English](#english) · [日本語](#日本語)

## English

Discount a cash-flow series. The reference is `numpy_financial.npv`. The first cash flow occurs at time zero. Rates must exceed −1.

From the workspace root

```sh
cargo run --locked -p numpy-financial-net-present-value
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rate":0.1,"flows":[-100,60,60]}' \
  http://127.0.0.1:8404/net-present-value
```

Example response

```json
4.132231404958667
```

Use `BIND_ADDR` to set the listen address or call `numpy_financial_net_present_value::net_present_value` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port numpy-financial-net-present-value` to check this endpoint against Python.

[numpy-financial 1.0.0](https://pypi.org/project/numpy-financial/1.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

キャッシュフローの正味現在価値を計算。Python原版の `numpy_financial.npv` に対応します。最初の支払いを時点0として、−1より大きい利率で割り引きます。

ワークスペースのルートで起動

```sh
cargo run --locked -p numpy-financial-net-present-value
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rate":0.1,"flows":[-100,60,60]}' \
  http://127.0.0.1:8404/net-present-value
```

応答例

```json
4.132231404958667
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `numpy_financial_net_present_value::net_present_value` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port numpy-financial-net-present-value` を付けると単体で検証できます。

[numpy-financial 1.0.0](https://pypi.org/project/numpy-financial/1.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
