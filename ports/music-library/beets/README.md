# beets-library

[English](#english) · [日本語](#日本語)

## English

Reads a consistent snapshot of the `items`, `albums` and attribute tables in a beets database at startup. Set `BEETS_DB` to a library file to open it read-only. Without a file, the server starts with two synthetic tracks.

| GET route | Response |
| --- | --- |
| `/item/` | An `items` array in default artist, album, disc and track order |
| `/item/{id}` | A single track, or 404 for a missing ID |
| `/stats` | Total numbers of tracks and albums, including empty albums |

The reader targets the pinned schema, standard multivalue tags and stored flexible fields. It also reports the size of accessible backing files at startup. Custom plugin value types, custom sort configurations, multi-ID requests and audio streaming are outside this port. Restart to pick up database changes.

Start the server

```sh
cargo run --locked -p beets-library
```

In a second terminal

```sh
curl 'http://127.0.0.1:8005/stats'
```

Set `BIND_ADDR` to change the default address, `127.0.0.1:8005`. Run the live Python comparison from the repository root.

```sh
sh tests/run_catalog_comparison.sh beets
```

[beetbox/beets](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/docs/plugins/web.rst) · [MIT](LICENSE)

## 日本語

起動時にbeetsのSQLiteライブラリを読み込みます。`BEETS_DB` にDBファイルを指定すると読み取り専用で開きます。省略時は架空の楽曲2件で動作します。

| GET パス | 応答 |
| --- | --- |
| `/item/` | アーティスト、アルバム、ディスク、曲順で並べた `items` 配列 |
| `/item/{id}` | 1件の曲情報。存在しないIDは404 |
| `/stats` | 曲数とアルバム数。空のアルバムも集計 |

対象は固定したスキーマの標準複数値タグと保存済みの追加フィールドです。読み取り可能な音声ファイルは起動時のサイズも返します。プラグイン独自の型、カスタムソート、複数ID指定、音声配信は対象外です。DB更新の反映には再起動してください。

サーバーの起動

```sh
cargo run --locked -p beets-library
```

別のターミナルから実行

```sh
curl 'http://127.0.0.1:8005/stats'
```

既定の待受先は `127.0.0.1:8005` です。`BIND_ADDR` で変更できます。原版との比較はリポジトリのルートから実行します。

```sh
sh tests/run_catalog_comparison.sh beets
```

[beetbox/beets](https://github.com/beetbox/beets/blob/61ae14e0f7291df1588b300b2ac72072bb697950/docs/plugins/web.rst) · [MIT](LICENSE)
