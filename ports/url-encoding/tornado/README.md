# tornado-url-escape

[English](#english) · [日本語](#日本語)

## English

Encode UTF-8 query components. The reference is `tornado.escape.url_escape`. With plus enabled, spaces become + and slashes are encoded. With plus disabled, slashes are preserved and spaces become %20.

From the workspace root

```sh
cargo run --locked -p tornado-url-escape
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"a/b c+東京","plus":true}' \
  http://127.0.0.1:8058/url-escape
```

Example response

```json
"a%2Fb+c%2B%E6%9D%B1%E4%BA%AC"
```

Use `BIND_ADDR` to set the listen address or call `tornado_url_escape::url_escape` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port tornado-url-escape` to check this endpoint against Python.

[tornado 6.6.1](https://pypi.org/project/tornado/6.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

クエリのUTF-8パーセント符号化。Python原版の `tornado.escape.url_escape` に対応します。plusが真なら空白を + に、スラッシュを %2F に変換します。偽ならスラッシュを保持し、空白を %20 に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p tornado-url-escape
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"a/b c+東京","plus":true}' \
  http://127.0.0.1:8058/url-escape
```

応答例

```json
"a%2Fb+c%2B%E6%9D%B1%E4%BA%AC"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tornado_url_escape::url_escape` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port tornado-url-escape` を付けると単体で検証できます。

[tornado 6.6.1](https://pypi.org/project/tornado/6.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
