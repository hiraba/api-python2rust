# kombu-inflate

[English](#english) · [日本語](#日本語)

## English

Decompress zlib message bodies. The reference is `kombu.compression.decompress`. Accepts one zlib stream as a byte array. Output is limited to 1 MiB.

From the workspace root

```sh
cargo run --locked -p kombu-inflate
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"body":[120,156,203,200,4,0,1,59,0,210]}' \
  http://127.0.0.1:8055/decompress
```

Example response

```json
[104,105]
```

Use `BIND_ADDR` to set the listen address or call `kombu_inflate::decompress` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port kombu-inflate` to check this endpoint against Python.

[kombu 5.7.0](https://pypi.org/project/kombu/5.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

zlib圧縮メッセージの展開。Python原版の `kombu.compression.decompress` に対応します。zlibストリームをバイト配列で受け付けます。展開後のサイズは最大1 MiBです。

ワークスペースのルートで起動

```sh
cargo run --locked -p kombu-inflate
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"body":[120,156,203,200,4,0,1,59,0,210]}' \
  http://127.0.0.1:8055/decompress
```

応答例

```json
[104,105]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `kombu_inflate::decompress` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port kombu-inflate` を付けると単体で検証できます。

[kombu 5.7.0](https://pypi.org/project/kombu/5.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
