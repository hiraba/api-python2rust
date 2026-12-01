# cachecontrol-expiry

[English](#english) · [日本語](#日本語)

## English

Calculate heuristic HTTP cache expiration. The reference is `cachecontrol.heuristics.LastModified.update_headers`. Uses integer Unix seconds for Date, Last-Modified and observation time (1970–2099). Returns the Expires timestamp or null when the heuristic adds no header.

From the workspace root

```sh
cargo run --locked -p cachecontrol-expiry
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":100000,"modified":90000,"now":100010,"status":200,"has_expires":false}' \
  http://127.0.0.1:8184/expiry
```

Example response

```json
101000
```

Use `BIND_ADDR` to set the listen address or call `cachecontrol_expiry::expiry` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port cachecontrol-expiry` to check this endpoint against Python.

[CacheControl 0.15.0](https://pypi.org/project/CacheControl/0.15.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

最終更新日時からキャッシュ期限を計算。Python原版の `cachecontrol.heuristics.LastModified.update_headers` に対応します。Date・Last-Modified・観測時刻を1970〜2099年のUnix秒で指定し、推定有効期限を返します。期限を追加しない場合はnullです。

ワークスペースのルートで起動

```sh
cargo run --locked -p cachecontrol-expiry
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":100000,"modified":90000,"now":100010,"status":200,"has_expires":false}' \
  http://127.0.0.1:8184/expiry
```

応答例

```json
101000
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `cachecontrol_expiry::expiry` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port cachecontrol-expiry` を付けると単体で検証できます。

[CacheControl 0.15.0](https://pypi.org/project/CacheControl/0.15.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
