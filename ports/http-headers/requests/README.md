# requests-links

[English](#english) · [日本語](#日本語)

## English

Parse HTTP Link headers and their parameters. `requests.utils.parse_header_links` is the Python reference. Pass the header value without its field name. Return one object per link, with a URL and parsed parameters. Parsing follows the delimiter and quote handling in the pinned Requests helper.

From the workspace root

```sh
cargo run --locked -p requests-links
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"header":"<page2>; rel=\"next\", <page1>; rel=\"prev\""}' \
  http://127.0.0.1:8027/parse-header-links
```

Example response

```json
[{"url":"page2","rel":"next"},{"url":"page1","rel":"prev"}]
```

Use `BIND_ADDR` to change the listener or call `requests_links::parse_header_links` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port requests-links`.

[requests 2.34.2](https://pypi.org/project/requests/2.34.2/) · [Apache-2.0](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

HTTP Linkヘッダーとパラメーターの解析。`requests.utils.parse_header_links` を移植しました。ヘッダー名を省いた値を渡します。各リンクのURLとパラメーターをオブジェクトで返します。区切り文字と引用符の扱いは固定したRequests版に準じます。

ワークスペースのルートから起動

```sh
cargo run --locked -p requests-links
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"header":"<page2>; rel=\"next\", <page1>; rel=\"prev\""}' \
  http://127.0.0.1:8027/parse-header-links
```

応答例

```json
[{"url":"page2","rel":"next"},{"url":"page1","rel":"prev"}]
```

待受先は `BIND_ADDR` で変更できます。Rustからは `requests_links::parse_header_links` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port requests-links` で選択できます。

[requests 2.34.2](https://pypi.org/project/requests/2.34.2/) · [Apache-2.0](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
