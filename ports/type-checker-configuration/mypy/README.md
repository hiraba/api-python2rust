# mypy-file-directives

[English](#english) · [日本語](#日本語)

## English

Extract file-level mypy directives with line numbers. The reference is `mypy.util.get_mypy_comments`. Recognizes the exact column-zero prefix and preserves directive text and one-based line numbers.

From the workspace root

```sh
cargo run --locked -p mypy-file-directives
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"# mypy: strict\nx = 1\n# mypy: warn-unused-ignores"}' \
  http://127.0.0.1:8237/file-directives
```

Example response

```json
[[1,"strict"],[3,"warn-unused-ignores"]]
```

Use `BIND_ADDR` to set the listen address or call `mypy_file_directives::file_directives` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port mypy-file-directives` to check this endpoint against Python.

[mypy 2.4.1](https://pypi.org/project/mypy/2.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

mypyのファイル単位ディレクティブと行番号を抽出。Python原版の `mypy.util.get_mypy_comments` に対応します。行頭の正確な接頭辞を識別し、本文と1始まりの行番号を保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p mypy-file-directives
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"# mypy: strict\nx = 1\n# mypy: warn-unused-ignores"}' \
  http://127.0.0.1:8237/file-directives
```

応答例

```json
[[1,"strict"],[3,"warn-unused-ignores"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `mypy_file_directives::file_directives` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port mypy-file-directives` を付けると単体で検証できます。

[mypy 2.4.1](https://pypi.org/project/mypy/2.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
