# intervaltree-overlap-query

[English](#english) · [日本語](#日本語)

## English

Query labelled half-open intervals. The reference is `intervaltree.IntervalTree.overlap`. Returns sorted, unique (start, end, label) triples intersecting the query range.

From the workspace root

```sh
cargo run --locked -p intervaltree-overlap-query
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"intervals":[[0,3,"A"],[2,5,"B"],[5,9,"C"]],"query":[3,6]}' \
  http://127.0.0.1:8385/overlap-query
```

Example response

```json
[[2,5,"B"],[5,9,"C"]]
```

Use `BIND_ADDR` to set the listen address or call `intervaltree_overlap_query::overlap_query` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port intervaltree-overlap-query` to check this endpoint against Python.

[intervaltree 3.2.1](https://pypi.org/project/intervaltree/3.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ラベル付き半開区間を検索。Python原版の `intervaltree.IntervalTree.overlap` に対応します。検索範囲に重なる区間を重複なく始点・終点・ラベル順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p intervaltree-overlap-query
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"intervals":[[0,3,"A"],[2,5,"B"],[5,9,"C"]],"query":[3,6]}' \
  http://127.0.0.1:8385/overlap-query
```

応答例

```json
[[2,5,"B"],[5,9,"C"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `intervaltree_overlap_query::overlap_query` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port intervaltree-overlap-query` を付けると単体で検証できます。

[intervaltree 3.2.1](https://pypi.org/project/intervaltree/3.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
