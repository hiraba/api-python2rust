# urllib3-backoff

[English](#english) · [日本語](#日本語)

## English

Compute retry backoff from redirect history. `urllib3.util.Retry.get_backoff_time` is the Python reference. In chronological order, `redirects` contains true for redirect responses and false for other failures. Count the trailing failures and apply the factor and optional maximum (default 120 seconds). Jitter is zero.

From the workspace root

```sh
cargo run --locked -p urllib3-backoff
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"backoff_factor":0.5,"redirects":[true,false,false,false]}' \
  http://127.0.0.1:8029/get-backoff-time
```

Example response

```json
2.0
```

Use `BIND_ADDR` to change the listener or call `urllib3_backoff::get_backoff_time` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port urllib3-backoff`.

[urllib3 2.8.0](https://pypi.org/project/urllib3/2.8.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

リダイレクト履歴から再試行間隔を計算。`urllib3.util.Retry.get_backoff_time` を移植しました。`redirects` は古い順で、リダイレクトがtrue、ほかの失敗がfalseです。末尾の連続失敗回数から指定倍率と上限（既定120秒）で待ち時間を計算します。ジッターは0です。

ワークスペースのルートから起動

```sh
cargo run --locked -p urllib3-backoff
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"backoff_factor":0.5,"redirects":[true,false,false,false]}' \
  http://127.0.0.1:8029/get-backoff-time
```

応答例

```json
2.0
```

待受先は `BIND_ADDR` で変更できます。Rustからは `urllib3_backoff::get_backoff_time` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port urllib3-backoff` で選択できます。

[urllib3 2.8.0](https://pypi.org/project/urllib3/2.8.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
