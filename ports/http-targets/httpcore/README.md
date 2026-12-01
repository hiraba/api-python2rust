# httpcore-url-parts

[English](#english) · [日本語](#日本語)

## English

Split HTTP URLs into transport components. The reference is `httpcore.URL`. Handles ASCII HTTP(S) URLs with DNS hostnames, optional numeric ports, paths and queries. Returns scheme, lowercase host, explicit port and request target.

From the workspace root

```sh
cargo run --locked -p httpcore-url-parts
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"url":"https://Example.org:8443/a?q=x#page"}' \
  http://127.0.0.1:8245/url-parts
```

Example response

```json
["https","example.org",8443,"/a?q=x"]
```

Use `BIND_ADDR` to set the listen address or call `httpcore_url_parts::url_parts` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port httpcore-url-parts` to check this endpoint against Python.

[httpcore 1.0.9](https://pypi.org/project/httpcore/1.0.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTTP URLをトランスポート用の要素に分解。Python原版の `httpcore.URL` に対応します。ASCIIのHTTP(S) URLを対象に、スキーム・小文字ホスト名・明示ポート・リクエスト対象を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p httpcore-url-parts
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"url":"https://Example.org:8443/a?q=x#page"}' \
  http://127.0.0.1:8245/url-parts
```

応答例

```json
["https","example.org",8443,"/a?q=x"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `httpcore_url_parts::url_parts` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port httpcore-url-parts` を付けると単体で検証できます。

[httpcore 1.0.9](https://pypi.org/project/httpcore/1.0.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
