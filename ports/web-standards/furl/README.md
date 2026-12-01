# furl-query-string

[English](#english) · [日本語](#日本語)

## English

Encode ordered URL query pairs. The reference is `furl.Query.encode`. Preserves repeated keys, quotes UTF-8 values and writes spaces as plus signs.

From the workspace root

```sh
cargo run --locked -p furl-query-string
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pairs":[["tag","tea & milk"],["tag","雪"]]}' \
  http://127.0.0.1:8307/query-string
```

Example response

```json
"tag=tea+%26+milk&tag=%E9%9B%AA"
```

Use `BIND_ADDR` to set the listen address or call `furl_query_string::query_string` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port furl-query-string` to check this endpoint against Python.

[furl 2.1.4](https://pypi.org/project/furl/2.1.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

順序付きクエリを符号化。Python原版の `furl.Query.encode` に対応します。同じキーを保持し、UTF-8値をエスケープして空白をプラス記号で表します。

ワークスペースのルートで起動

```sh
cargo run --locked -p furl-query-string
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pairs":[["tag","tea & milk"],["tag","雪"]]}' \
  http://127.0.0.1:8307/query-string
```

応答例

```json
"tag=tea+%26+milk&tag=%E9%9B%AA"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `furl_query_string::query_string` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port furl-query-string` を付けると単体で検証できます。

[furl 2.1.4](https://pypi.org/project/furl/2.1.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
