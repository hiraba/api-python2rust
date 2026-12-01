# docstring-google-args

[English](#english) · [日本語](#日本語)

## English

Parse Google-style parameter documentation. The reference is `docstring_parser.parse`. Accepts a one-line summary and an optional Args section with one typed or untyped parameter per line.

From the workspace root

```sh
cargo run --locked -p docstring-google-args
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Load a file.\n\nArgs:\n    path (str): Input path.\n    mode: Open mode."}' \
  http://127.0.0.1:8264/google-args
```

Example response

```json
["Load a file.",[["path","str","Input path."],["mode",null,"Open mode."]]]
```

Use `BIND_ADDR` to set the listen address or call `docstring_google_args::google_args` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port docstring-google-args` to check this endpoint against Python.

[docstring-parser 0.18.0](https://pypi.org/project/docstring-parser/0.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Google形式の引数ドキュメントを解析。Python原版の `docstring_parser.parse` に対応します。1行の概要と任意のArgs節に対応し、各行から引数名・型・説明を抽出します。

ワークスペースのルートで起動

```sh
cargo run --locked -p docstring-google-args
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Load a file.\n\nArgs:\n    path (str): Input path.\n    mode: Open mode."}' \
  http://127.0.0.1:8264/google-args
```

応答例

```json
["Load a file.",[["path","str","Input path."],["mode",null,"Open mode."]]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `docstring_google_args::google_args` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port docstring-google-args` を付けると単体で検証できます。

[docstring-parser 0.18.0](https://pypi.org/project/docstring-parser/0.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
