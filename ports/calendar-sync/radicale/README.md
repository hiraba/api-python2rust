# radicale-events

[English](#english) · [日本語](#日本語)

## English

Set `CALENDAR_ROOT` to a directory of published calendar collections. Place each serialized UTF-8 iCalendar resource at `<collection>/<event>.ics`. A Radicale multifilesystem storage collection’s parent directory has this layout. Select only collections you intend to serve to every client that can reach the listener. This reader has no user accounts or CalDAV access rules.

`GET /{collection}/{event}.ics` returns `text/calendar; charset=utf-8`, CRLF line endings, the quoted SHA-256 ETag of the response bytes, and a Last-Modified header when available. Changes on disk appear on the next read. Missing resources return 404. The input limit is 16 MiB. Use Radicale to create, authorize or synchronize collections.

From the repository root

```sh
CALENDAR_ROOT=ports/calendar-sync/radicale/example cargo run --locked -p radicale-events
```

In a second terminal

```sh
curl -i 'http://127.0.0.1:8012/team.ics/meeting.ics'
```

Set `BIND_ADDR` to change the default listener at `127.0.0.1:8012`. Run the comparison against the pinned Python 3.11 reference on Linux or macOS.

```sh
sh tests/run_catalog_comparison.sh radicale
```

[Radicale 3.9.2](https://github.com/Kozea/Radicale/tree/c21fa452214211a487536d963cd659b86dd752a5/radicale/app) · [GPL-3.0-or-later](LICENSE)

## 日本語

公開するカレンダーの親ディレクトリを `CALENDAR_ROOT` に指定し、UTF-8のiCalendarデータを `<コレクション>/<予定>.ics` に置きます。Radicaleのmultifilesystemストレージでは、対象コレクションの親ディレクトリがこの構造です。Rust版にはユーザー別のアクセス制御がないため、接続者に公開する予定だけを配置してください。

`GET /{コレクション}/{予定}.ics` は `text/calendar; charset=utf-8`、CRLF改行の本文、そのSHA-256から作る引用符付きETagを返します。ファイル時刻を取得できる場合はLast-Modifiedも返します。変更は次回の取得時に反映し、存在しない予定は404です。入力上限は16 MiBです。登録・認可・同期には原版のRadicaleを使います。

リポジトリのルートから起動

```sh
CALENDAR_ROOT=ports/calendar-sync/radicale/example cargo run --locked -p radicale-events
```

別のターミナルから取得

```sh
curl -i 'http://127.0.0.1:8012/team.ics/meeting.ics'
```

待受先は既定で `127.0.0.1:8012` です。`BIND_ADDR` で変更できます。Linux・macOSでPython 3.11を用意すると、固定した原版との比較テストを実行できます。

```sh
sh tests/run_catalog_comparison.sh radicale
```

[Radicale 3.9.2](https://github.com/Kozea/Radicale/tree/c21fa452214211a487536d963cd659b86dd752a5/radicale/app) · [GPL-3.0-or-later](LICENSE)
