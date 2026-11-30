# fsspec-compression

[English](#english) · [日本語](#日本語)

## English

Infer built-in compression from POSIX paths. The reference is `fsspec.utils.infer_compression`. Uses the built-in gzip, bzip2, zip, lzma and xz registry. Unknown suffixes return null.

From the workspace root

```sh
cargo run --locked -p fsspec-compression
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"path":"records/archive.TAR.GZ"}' \
  http://127.0.0.1:8076/infer-compression
```

Example response

```json
"gzip"
```

Use `BIND_ADDR` to set the listen address or call `fsspec_compression::infer_compression` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port fsspec-compression` to check this endpoint against Python.

[fsspec 2026.9.0](https://pypi.org/project/fsspec/2026.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

POSIXパスから標準圧縮形式を推定。Python原版の `fsspec.utils.infer_compression` に対応します。標準のgzip、bzip2、zip、lzma、xzを対象にし、未知の拡張子にはnullを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p fsspec-compression
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"path":"records/archive.TAR.GZ"}' \
  http://127.0.0.1:8076/infer-compression
```

応答例

```json
"gzip"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `fsspec_compression::infer_compression` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port fsspec-compression` を付けると単体で検証できます。

[fsspec 2026.9.0](https://pypi.org/project/fsspec/2026.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
