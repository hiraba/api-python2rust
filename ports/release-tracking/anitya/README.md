# anitya-projects

[English](#english) · [日本語](#日本語)

## English

Use `GET /api/v2/projects/`. The `page` parameter starts at 1. `items_per_page` defaults to 25 and accepts 1–250. Responses include `page`, `items_per_page`, `total_items` and `items`. Filters `name` and `ecosystem` match whole values case-insensitively for ASCII. Projects are ordered by name and ecosystem. Out-of-range pages return an empty list and the filtered total. Invalid pagination returns 400.

Set `PROJECTS_FILE` to a JSON array of complete upstream project records. For a full export, concatenate the `items` arrays from all pages. The server preserves exported version histories, stable versions and timestamps. It loads the catalog at startup. The demo has three synthetic projects. Upstream polling and release detection are outside this read API.

Start the server

```sh
cargo run --locked -p anitya-projects
```

In a second terminal

```sh
curl 'http://127.0.0.1:8009/api/v2/projects/?items_per_page=2&page=1'
```

Set `BIND_ADDR` to change the default address, `127.0.0.1:8009`. Run the live Python comparison from the repository root.

```sh
sh tests/run_catalog_comparison.sh anitya
```

[fedora-infra/anitya](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/anitya/api_v2.py) · [GPL-2.0-or-later](LICENSE)

## 日本語

パスは `GET /api/v2/projects/` です。`page` は1から、`items_per_page` は既定25・範囲1〜250です。応答のキーは `page`、`items_per_page`、`total_items`、`items` です。`name`、`ecosystem` はASCIIの大文字小文字を区別しない完全一致で、名前・エコシステム順に並びます。最終ページを超えると空配列と該当総数、不正なページ指定には400を返します。

`PROJECTS_FILE` に原版の完全なプロジェクト項目を並べたJSON配列を指定します。全件を使う場合は全ページの `items` を連結してください。履歴、安定版、時刻は取得時点の値を保持し、起動時に読み込みます。組み込みサンプルは架空の3件です。外部リリースの巡回・検出は対象外です。

サーバーの起動

```sh
cargo run --locked -p anitya-projects
```

別のターミナルから実行

```sh
curl 'http://127.0.0.1:8009/api/v2/projects/?items_per_page=2&page=1'
```

既定の待受先は `127.0.0.1:8009` です。`BIND_ADDR` で変更できます。原版との比較はリポジトリのルートから実行します。

```sh
sh tests/run_catalog_comparison.sh anitya
```

[fedora-infra/anitya](https://github.com/fedora-infra/anitya/blob/2852048f14ccd25164e80f612fc5a14e0d4dc930/anitya/api_v2.py) · [GPL-2.0-or-later](LICENSE)
