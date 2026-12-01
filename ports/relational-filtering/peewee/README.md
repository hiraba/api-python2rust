# peewee-membership

[English](#english) · [日本語](#日本語)

## English

Filter and order rows by a membership query. The reference is `peewee.Model.select, Field.in_ and order_by`. Models a SQLite table of (name, age) rows. Filters by integer ages, then orders by name and insertion order for ties. Duplicates are preserved.

From the workspace root

```sh
cargo run --locked -p peewee-membership
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[["Zoe",22],["Ada",30],["Al",22]],"ages":[22]}' \
  http://127.0.0.1:8183/select-rows
```

Example response

```json
[["Al",22],["Zoe",22]]
```

Use `BIND_ADDR` to set the listen address or call `peewee_membership::select_rows` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port peewee-membership` to check this endpoint against Python.

[peewee 4.5.3](https://pypi.org/project/peewee/4.5.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

IN条件で行を抽出して名前順に整列。Python原版の `peewee.Model.select, Field.in_ and order_by` に対応します。名前・年齢のSQLiteテーブルに対する検索を再現します。整数の年齢を指定し、名前順、同名では挿入順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p peewee-membership
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[["Zoe",22],["Ada",30],["Al",22]],"ages":[22]}' \
  http://127.0.0.1:8183/select-rows
```

応答例

```json
[["Al",22],["Zoe",22]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `peewee_membership::select_rows` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port peewee-membership` を付けると単体で検証できます。

[peewee 4.5.3](https://pypi.org/project/peewee/4.5.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
