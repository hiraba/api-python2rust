# boltons-chunked

[English](#english) · [日本語](#日本語)

## English

Partition JSON arrays into successive chunks. The reference is `boltons.iterutils.chunked`. Accepts a positive chunk size. The final chunk keeps its actual length.

From the workspace root

```sh
cargo run --locked -p boltons-chunked
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":["a","b","c","d","e"],"size":2}' \
  http://127.0.0.1:8079/chunked
```

Example response

```json
[["a","b"],["c","d"],["e"]]
```

Use `BIND_ADDR` to set the listen address or call `boltons_chunked::chunked` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port boltons-chunked` to check this endpoint against Python.

[boltons 26.2.0](https://pypi.org/project/boltons/26.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

JSON配列を指定幅で分割。Python原版の `boltons.iterutils.chunked` に対応します。正の分割幅を指定します。最後のチャンクは残った要素数のまま返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p boltons-chunked
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":["a","b","c","d","e"],"size":2}' \
  http://127.0.0.1:8079/chunked
```

応答例

```json
[["a","b"],["c","d"],["e"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `boltons_chunked::chunked` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port boltons-chunked` を付けると単体で検証できます。

[boltons 26.2.0](https://pypi.org/project/boltons/26.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
