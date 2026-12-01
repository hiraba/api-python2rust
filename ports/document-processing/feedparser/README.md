# feedparser-rss-items

[English](#english) · [日本語](#日本語)

## English

Read RSS item titles and links. The reference is `feedparser.parse`. Reads RSS 2.0 channels with plain item titles and absolute links. Missing fields are returned as null.

From the workspace root

```sh
cargo run --locked -p feedparser-rss-items
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"xml":"<rss version=\"2.0\"><channel><item><title>Tea &amp; milk</title><link>https://example.org/a</link></item></channel></rss>"}' \
  http://127.0.0.1:8330/rss-items
```

Example response

```json
[["Tea & milk","https://example.org/a"]]
```

Use `BIND_ADDR` to set the listen address or call `feedparser_rss_items::rss_items` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port feedparser-rss-items` to check this endpoint against Python.

[feedparser 6.0.14](https://pypi.org/project/feedparser/6.0.14/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

RSSの見出しとリンクを抽出。Python原版の `feedparser.parse` に対応します。RSS 2.0のitemからプレーンテキストのタイトルと絶対リンクを取り出し、欠けた項目はnullにします。

ワークスペースのルートで起動

```sh
cargo run --locked -p feedparser-rss-items
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"xml":"<rss version=\"2.0\"><channel><item><title>Tea &amp; milk</title><link>https://example.org/a</link></item></channel></rss>"}' \
  http://127.0.0.1:8330/rss-items
```

応答例

```json
[["Tea & milk","https://example.org/a"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `feedparser_rss_items::rss_items` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port feedparser-rss-items` を付けると単体で検証できます。

[feedparser 6.0.14](https://pypi.org/project/feedparser/6.0.14/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
