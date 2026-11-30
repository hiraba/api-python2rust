# kubernetes-quantity

[English](#english) · [日本語](#日本語)

## English

Parse CPU and memory quantities as exact decimals. The reference is `kubernetes.utils.quantity.parse_quantity`. Fixed-point input up to nine significant digits and nine fractional places with standard decimal or binary SI suffixes. Returns a normalized decimal string.

From the workspace root

```sh
cargo run --locked -p kubernetes-quantity
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"1.5Gi"}' \
  http://127.0.0.1:8104/quantity
```

Example response

```json
"1610612736"
```

Use `BIND_ADDR` to set the listen address or call `kubernetes_quantity::quantity` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port kubernetes-quantity` to check this endpoint against Python.

[kubernetes 37.0.3](https://pypi.org/project/kubernetes/37.0.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CPU・メモリのリソース量を正確な十進値へ変換。Python原版の `kubernetes.utils.quantity.parse_quantity` に対応します。標準の十進・二進SI接尾辞と、有効数字9桁・小数部9桁までの固定小数を扱います。正規化した十進文字列を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p kubernetes-quantity
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"1.5Gi"}' \
  http://127.0.0.1:8104/quantity
```

応答例

```json
"1610612736"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `kubernetes_quantity::quantity` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port kubernetes-quantity` を付けると単体で検証できます。

[kubernetes 37.0.3](https://pypi.org/project/kubernetes/37.0.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
