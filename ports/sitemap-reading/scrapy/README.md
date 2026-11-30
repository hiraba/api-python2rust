# scrapy-sitemap

[English](#english) · [日本語](#日本語)

## English

Read entries in sitemap and sitemap-index XML. The reference is `scrapy.utils._sitemap.Sitemap`. Accepts well-formed urlset and sitemapindex documents without DTDs. Flat entry fields use local element names; alternate links collect href values.

From the workspace root

```sh
cargo run --locked -p scrapy-sitemap
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"xml":"<urlset><url><loc>https://example.org/</loc><priority>0.5</priority></url></urlset>"}' \
  http://127.0.0.1:8100/entries
```

Example response

```json
[{"loc":"https://example.org/","priority":"0.5"}]
```

Use `BIND_ADDR` to set the listen address or call `scrapy_sitemap::entries` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port scrapy-sitemap` to check this endpoint against Python.

[Scrapy 2.20.0](https://pypi.org/project/Scrapy/2.20.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

サイトマップXMLとインデックスの項目を抽出。Python原版の `scrapy.utils._sitemap.Sitemap` に対応します。DTDを含まない整形式のurlsetとsitemapindexを扱います。直下のフィールドはローカル名で取り出し、alternateリンクはhrefの配列にまとめます。

ワークスペースのルートで起動

```sh
cargo run --locked -p scrapy-sitemap
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"xml":"<urlset><url><loc>https://example.org/</loc><priority>0.5</priority></url></urlset>"}' \
  http://127.0.0.1:8100/entries
```

応答例

```json
[{"loc":"https://example.org/","priority":"0.5"}]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `scrapy_sitemap::entries` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port scrapy-sitemap` を付けると単体で検証できます。

[Scrapy 2.20.0](https://pypi.org/project/Scrapy/2.20.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
