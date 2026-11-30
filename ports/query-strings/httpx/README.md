# httpx-query

[English](#english) · [日本語](#日本語)

## English

Decode grouped multi-value query parameters. `httpx.QueryParams.multi_items` is the Python reference. Pass a query string with no leading question mark. Percent escapes and plus signs are decoded. Repeated values are grouped by key, retaining first-seen key order and value order.

From the workspace root

```sh
cargo run --locked -p httpx-query
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"query":"tag=a&x=1&tag=b"}' \
  http://127.0.0.1:8028/multi-items
```

Example response

```json
[["tag","a"],["tag","b"],["x","1"]]
```

Use `BIND_ADDR` to change the listener or call `httpx_query::multi_items` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port httpx-query`.

[httpx 0.29.0](https://pypi.org/project/httpx/0.29.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

複数値を持つクエリ文字列の復号。`httpx.QueryParams.multi_items` を移植しました。先頭の疑問符を省いたクエリ文字列を指定します。パーセント表記とプラス記号を復号し、同名の値をキーの初出順・値の出現順でまとめます。

ワークスペースのルートから起動

```sh
cargo run --locked -p httpx-query
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"query":"tag=a&x=1&tag=b"}' \
  http://127.0.0.1:8028/multi-items
```

応答例

```json
[["tag","a"],["tag","b"],["x","1"]]
```

待受先は `BIND_ADDR` で変更できます。Rustからは `httpx_query::multi_items` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port httpx-query` で選択できます。

[httpx 0.29.0](https://pypi.org/project/httpx/0.29.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
