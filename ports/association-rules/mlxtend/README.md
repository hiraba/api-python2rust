# mlxtend-frequent-itemsets

[English](#english) · [日本語](#日本語)

## English

Find frequent itemsets in transactions. The reference is `mlxtend.frequent_patterns.apriori`. Enumerates frequent itemsets through the requested size using support-based pruning. Accepts up to 16 distinct items and nonempty transaction lists.

From the workspace root

```sh
cargo run --locked -p mlxtend-frequent-itemsets
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"transactions":[["tea","milk"],["tea"],["milk"]],"min_support":0.5,"max_size":2}' \
  http://127.0.0.1:8283/frequent-itemsets
```

Example response

```json
[[["milk"],0.6666666666666666],[["tea"],0.6666666666666666]]
```

Use `BIND_ADDR` to set the listen address or call `mlxtend_frequent_itemsets::frequent_itemsets` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port mlxtend-frequent-itemsets` to check this endpoint against Python.

[mlxtend 0.25.0](https://pypi.org/project/mlxtend/0.25.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

取引データから頻出アイテム集合を抽出。Python原版の `mlxtend.frequent_patterns.apriori` に対応します。最大16種類の品目について、最小支持度と最大集合サイズを指定して頻出集合を求めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p mlxtend-frequent-itemsets
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"transactions":[["tea","milk"],["tea"],["milk"]],"min_support":0.5,"max_size":2}' \
  http://127.0.0.1:8283/frequent-itemsets
```

応答例

```json
[[["milk"],0.6666666666666666],[["tea"],0.6666666666666666]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `mlxtend_frequent_itemsets::frequent_itemsets` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port mlxtend-frequent-itemsets` を付けると単体で検証できます。

[mlxtend 0.25.0](https://pypi.org/project/mlxtend/0.25.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
