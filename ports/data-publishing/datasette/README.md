# datasette-rows

[English](#english) · [日本語](#日本語)

## English

Read ordinary SQLite tables as JSON arrays through a subset of the Datasette API. The built-in `books` table lets you try the server immediately.

```sh
cargo run --locked -p datasette-rows
```

To use your own database, set `DATABASE_PATH` to a SQLite file. The server opens it read-only. The database name in the URL is always `data`, and each ordinary table in the file is accessible by name.

```sh
DATABASE_PATH=./books.db cargo run --locked -p datasette-rows
```

| Request | Response |
| --- | --- |
| `GET /data/books.json?_shape=array` | One object per row, keyed by column name |
| `GET /data/books.json?_shape=arrayfirst` | The first value from each row |
| `GET /data/books.json?_shape=array&_size=1` | Just the first row |

The default limit is 100 rows. Set `_size` to a value from 1 to 1000. Rows are ordered by primary key. For tables without a primary key, `rowid` is the first column and determines the order. A BLOB containing valid UTF-8 becomes a string. Other BLOBs become objects containing Base64 data.

Supported query parameters are `_shape` (required) and `_size`. Pagination, filters, arbitrary SQL, views, virtual tables, writes and the web UI are outside this port's scope.

Based on Datasette 0.65.1, distributed under Apache-2.0. [Table queries](https://github.com/simonw/datasette/blob/b9bcd6b6aefe77539abf10c073c1f6666f464e01/datasette/views/table.py) · [JSON renderer](https://github.com/simonw/datasette/blob/b9bcd6b6aefe77539abf10c073c1f6666f464e01/datasette/renderer.py) · [License](LICENSE)

## 日本語

SQLite の通常テーブルを JSON 配列で読み出す Datasette の部分移植です。サンプルの books テーブルを使う場合、DB ファイルの準備は不要です。

```sh
cargo run --locked -p datasette-rows
```

自分の SQLite ファイルを使う場合は、読み取り専用で開くファイルを指定します。URL のデータベース名は常に `data` です。対象ファイル内の通常テーブルは名前を指定して読み取れます。

```sh
DATABASE_PATH=./books.db cargo run --locked -p datasette-rows
```

| リクエスト | 応答 |
| --- | --- |
| `GET /data/books.json?_shape=array` | 各行を列名付きオブジェクトで返す |
| `GET /data/books.json?_shape=arrayfirst` | 各行の先頭列の値を返す |
| `GET /data/books.json?_shape=array&_size=1` | 先頭の1行を返す |

既定は先頭100行で、`_size` は1〜1000です。行は主キーの順、主キーがなければ rowid 順に並びます。後者では rowid が先頭列になります。BLOB は UTF-8 文字列として読める場合は文字列、それ以外は Base64 付きオブジェクトで返します。

対応するクエリは `_shape`（必須）と `_size` です。ページ移動、フィルター、任意 SQL、ビュー、仮想テーブル、書き込み、Web UI は移植対象外です。

Python 原版は Datasette 0.65.1、ライセンスは Apache-2.0 です。[表の取得処理](https://github.com/simonw/datasette/blob/b9bcd6b6aefe77539abf10c073c1f6666f464e01/datasette/views/table.py) · [JSON 応答処理](https://github.com/simonw/datasette/blob/b9bcd6b6aefe77539abf10c073c1f6666f464e01/datasette/renderer.py) · [ライセンス全文](LICENSE)
