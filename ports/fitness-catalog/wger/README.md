# wger-catalog

[English](#english) · [日本語](#日本語)

## English

Read `GET /api/v2/equipment/` and `GET /api/v2/exercisecategory/`. Each result has an `id` and a `name`. Results are ordered by name, then ID. The response includes `count`, `next`, `previous` and `results`. Supported parameters are exact `name`, `limit` (default 20, maximum 999) and `offset`. Pagination links use the incoming HTTP host.

Set `WGER_DB` to an existing SQLite database with the upstream `exercises_equipment` and `exercises_exercisecategory` tables. The process reads both catalogs at startup. The built-in demo uses synthetic records; no wger exercise content is bundled. Custom ordering, exercise details and writes are outside this subset.

Start the server

```sh
cargo run --locked -p wger-catalog
```

In a second terminal

```sh
curl 'http://127.0.0.1:8008/api/v2/equipment/?limit=2'
```

Set `BIND_ADDR` to change the default address, `127.0.0.1:8008`. Run the live Python comparison from the repository root.

```sh
sh tests/run_catalog_comparison.sh wger
```

[wger-project/wger](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/wger/exercises/api/views.py) · [AGPL-3.0-or-later](LICENSE)

## 日本語

パスは `GET /api/v2/equipment/` と `GET /api/v2/exercisecategory/` です。項目は `id` と `name` を持ち、名前・ID順に並びます。応答は `count`、`next`、`previous`、`results` を含みます。`name` の完全一致、`limit`（既定20、最大999）、`offset` に対応します。ページリンクはリクエストのHTTPホストを使います。

`WGER_DB` に原版の `exercises_equipment` と `exercises_exercisecategory` を持つSQLiteファイルを指定すると、起動時に両テーブルを読み取ります。サンプルには架空のデータを使用しています。任意の並べ替え、種目の詳細、更新APIは対象外です。

サーバーの起動

```sh
cargo run --locked -p wger-catalog
```

別のターミナルから実行

```sh
curl 'http://127.0.0.1:8008/api/v2/equipment/?limit=2'
```

既定の待受先は `127.0.0.1:8008` です。`BIND_ADDR` で変更できます。原版との比較はリポジトリのルートから実行します。

```sh
sh tests/run_catalog_comparison.sh wger
```

[wger-project/wger](https://github.com/wger-project/wger/blob/6a8c5f7d67b50fe12f833b09dd67b47f527c65bf/wger/exercises/api/views.py) · [AGPL-3.0-or-later](LICENSE)
