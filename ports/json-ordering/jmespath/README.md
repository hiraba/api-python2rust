# jmespath-sort-by

[English](#english) · [日本語](#日本語)

## English

Sort JSON objects by a string-valued field. The reference is `jmespath.search (sort_by)`. Implements sort_by(@, &field) for one literal object key and string sort keys. Missing or non-string keys return an error.

From the workspace root

```sh
cargo run --locked -p jmespath-sort-by
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[{"name":"pear"},{"name":"apple"}],"field":"name"}' \
  http://127.0.0.1:8077/sort-by
```

Example response

```json
[{"name":"apple"},{"name":"pear"}]
```

Use `BIND_ADDR` to set the listen address or call `jmespath_sort_by::sort_by` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port jmespath-sort-by` to check this endpoint against Python.

[jmespath 1.1.0](https://pypi.org/project/jmespath/1.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

文字列フィールドでJSONオブジェクトを安定ソート。Python原版の `jmespath.search (sort_by)` に対応します。単一のキーを参照するsort_by(@, &field)を実装します。ソートキーは文字列で、欠損・異なる型はエラーです。

ワークスペースのルートで起動

```sh
cargo run --locked -p jmespath-sort-by
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[{"name":"pear"},{"name":"apple"}],"field":"name"}' \
  http://127.0.0.1:8077/sort-by
```

応答例

```json
[{"name":"apple"},{"name":"pear"}]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `jmespath_sort_by::sort_by` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port jmespath-sort-by` を付けると単体で検証できます。

[jmespath 1.1.0](https://pypi.org/project/jmespath/1.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
