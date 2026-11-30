# cachetools-lru

[English](#english) · [日本語](#日本語)

## English

Replay reads, writes and deletions in an LRU cache. `cachetools.LRUCache` is the Python reference. Each request creates a cache with a positive entry limit and unit entry weights. Operations are put, get and delete on string keys. Return successful reads and final entries; missing keys return 422. Read results are capped at 4 MiB.

From the workspace root

```sh
cargo run --locked -p cachetools-lru
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"maxsize":2,"operations":[{"op":"put","key":"a","value":1},{"op":"get","key":"a"}]}' \
  http://127.0.0.1:8051/simulate
```

Example response

```json
{"reads":[1],"entries":{"a":1}}
```

Use `BIND_ADDR` to change the listener or call `cachetools_lru::simulate` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port cachetools-lru`.

[cachetools 8.0.4](https://pypi.org/project/cachetools/8.0.4/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

LRUキャッシュの読み書き・削除と追い出しを再現。`cachetools.LRUCache` を移植しました。リクエストごとに件数上限付きのキャッシュを作成し、文字列キーのput・get・deleteを順に実行します。取得値と最終内容を返し、未知のキーは422です。読み出し結果は4 MiBまでです。

ワークスペースのルートから起動

```sh
cargo run --locked -p cachetools-lru
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"maxsize":2,"operations":[{"op":"put","key":"a","value":1},{"op":"get","key":"a"}]}' \
  http://127.0.0.1:8051/simulate
```

応答例

```json
{"reads":[1],"entries":{"a":1}}
```

待受先は `BIND_ADDR` で変更できます。Rustからは `cachetools_lru::simulate` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port cachetools-lru` で選択できます。

[cachetools 8.0.4](https://pypi.org/project/cachetools/8.0.4/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
