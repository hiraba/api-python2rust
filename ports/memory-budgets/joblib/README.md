# joblib-memory

[English](#english) · [日本語](#日本語)

## English

Convert memory-budget strings to bytes. The reference is `joblib.disk.memstr_to_bytes`. Supports finite ASCII decimal numbers with K, M or G suffixes and signed 64-bit results. Fractional bytes truncate toward zero.

From the workspace root

```sh
cargo run --locked -p joblib-memory
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"1.5M"}' \
  http://127.0.0.1:8072/memstr-to-bytes
```

Example response

```json
1572864
```

Use `BIND_ADDR` to set the listen address or call `joblib_memory::memstr_to_bytes` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port joblib-memory` to check this endpoint against Python.

[joblib 1.6.0](https://pypi.org/project/joblib/1.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

メモリ予算の文字列をバイトに換算。Python原版の `joblib.disk.memstr_to_bytes` に対応します。ASCIIの有限な十進数にK・M・Gを付けて指定し、結果は符号付き64ビット整数で返します。1バイト未満はゼロ方向に切り捨てます。

ワークスペースのルートで起動

```sh
cargo run --locked -p joblib-memory
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"1.5M"}' \
  http://127.0.0.1:8072/memstr-to-bytes
```

応答例

```json
1572864
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `joblib_memory::memstr_to_bytes` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port joblib-memory` を付けると単体で検証できます。

[joblib 1.6.0](https://pypi.org/project/joblib/1.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
