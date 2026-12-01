# tinydb-field-search

[English](#english) · [日本語](#日本語)

## English

Find documents by a nested string field. The reference is `tinydb.table.Table.search and Query`. Traverses named object keys and returns matching documents in insertion order, including duplicates.

From the workspace root

```sh
cargo run --locked -p tinydb-field-search
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"documents":[{"user":{"city":"Kyoto"}},{"user":{"city":"Tokyo"}}],"path":["user","city"],"value":"Kyoto"}' \
  http://127.0.0.1:8153/search-field
```

Example response

```json
[{"user":{"city":"Kyoto"}}]
```

Use `BIND_ADDR` to set the listen address or call `tinydb_field_search::search_field` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port tinydb-field-search` to check this endpoint against Python.

[tinydb 4.9.0](https://pypi.org/project/tinydb/4.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

入れ子の文字列フィールドで文書を検索。Python原版の `tinydb.table.Table.search and Query` に対応します。オブジェクト内のキーを順にたどり、一致する文字列を持つ文書を重複も含めて挿入順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p tinydb-field-search
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"documents":[{"user":{"city":"Kyoto"}},{"user":{"city":"Tokyo"}}],"path":["user","city"],"value":"Kyoto"}' \
  http://127.0.0.1:8153/search-field
```

応答例

```json
[{"user":{"city":"Kyoto"}}]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tinydb_field_search::search_field` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port tinydb-field-search` を付けると単体で検証できます。

[tinydb 4.9.0](https://pypi.org/project/tinydb/4.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
