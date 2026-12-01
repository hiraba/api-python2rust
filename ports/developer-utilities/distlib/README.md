# distlib-quote-executable

[English](#english) · [日本語](#日本語)

## English

Quote executable paths for script headers. The reference is `distlib.scripts.enquote_executable`. Handles paths containing spaces and the /usr/bin/env prefix.

From the workspace root

```sh
cargo run --locked -p distlib-quote-executable
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"path":"/usr/bin/env /my tools/python"}' \
  http://127.0.0.1:8295/quote-executable
```

Example response

```json
"/usr/bin/env \"/my tools/python\""
```

Use `BIND_ADDR` to set the listen address or call `distlib_quote_executable::quote_executable` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port distlib-quote-executable` to check this endpoint against Python.

[distlib 0.4.4](https://pypi.org/project/distlib/0.4.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

スクリプトヘッダーの実行パスを引用。Python原版の `distlib.scripts.enquote_executable` に対応します。空白を含むパスと/usr/bin/env経由の起動に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p distlib-quote-executable
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"path":"/usr/bin/env /my tools/python"}' \
  http://127.0.0.1:8295/quote-executable
```

応答例

```json
"/usr/bin/env \"/my tools/python\""
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `distlib_quote_executable::quote_executable` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port distlib-quote-executable` を付けると単体で検証できます。

[distlib 0.4.4](https://pypi.org/project/distlib/0.4.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
