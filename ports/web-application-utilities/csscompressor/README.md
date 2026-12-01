# csscompressor-compact-lengths

[English](#english) · [日本語](#日本語)

## English

Minify CSS length declarations. The reference is `csscompressor.compress`. Compacts a simple tag rule containing width, height, padding or margin declarations with a single nonnegative integer px value; zero loses its unit.

From the workspace root

```sh
cargo run --locked -p csscompressor-compact-lengths
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"selector":"article","declarations":[["width",320],["margin",0]]}' \
  http://127.0.0.1:8372/compact-lengths
```

Example response

```json
"article{width:320px;margin:0}"
```

Use `BIND_ADDR` to set the listen address or call `csscompressor_compact_lengths::compact_lengths` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port csscompressor-compact-lengths` to check this endpoint against Python.

[csscompressor 0.9.5](https://pypi.org/project/csscompressor/0.9.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CSSの長さ指定を圧縮。Python原版の `csscompressor.compress` に対応します。単純なタグ規則のwidth・height・padding・marginについて、非負整数pxを圧縮し、ゼロの単位を省きます。

ワークスペースのルートで起動

```sh
cargo run --locked -p csscompressor-compact-lengths
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"selector":"article","declarations":[["width",320],["margin",0]]}' \
  http://127.0.0.1:8372/compact-lengths
```

応答例

```json
"article{width:320px;margin:0}"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `csscompressor_compact_lengths::compact_lengths` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port csscompressor-compact-lengths` を付けると単体で検証できます。

[csscompressor 0.9.5](https://pypi.org/project/csscompressor/0.9.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
