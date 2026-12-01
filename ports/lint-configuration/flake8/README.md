# flake8-file-codes

[English](#english) · [日本語](#日本語)

## English

Parse per-file lint exclusions. The reference is `flake8.utils.parse_files_to_codes_mapping`. Supports one file pattern per line followed by a colon and comma-separated uppercase rule codes.

From the workspace root

```sh
cargo run --locked -p flake8-file-codes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"tests/*.py: E501, F401\n__init__.py: F401"}' \
  http://127.0.0.1:8238/file-codes
```

Example response

```json
[["tests/*.py",["E501","F401"]],["__init__.py",["F401"]]]
```

Use `BIND_ADDR` to set the listen address or call `flake8_file_codes::file_codes` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port flake8-file-codes` to check this endpoint against Python.

[flake8 7.5.0](https://pypi.org/project/flake8/7.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ファイル別のlint除外コードを解析。Python原版の `flake8.utils.parse_files_to_codes_mapping` に対応します。各行にファイルパターンとコロン、カンマ区切りの大文字ルールコードを指定します。

ワークスペースのルートで起動

```sh
cargo run --locked -p flake8-file-codes
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"tests/*.py: E501, F401\n__init__.py: F401"}' \
  http://127.0.0.1:8238/file-codes
```

応答例

```json
[["tests/*.py",["E501","F401"]],["__init__.py",["F401"]]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `flake8_file_codes::file_codes` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port flake8-file-codes` を付けると単体で検証できます。

[flake8 7.5.0](https://pypi.org/project/flake8/7.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
