# typer-command-name

[English](#english) · [日本語](#日本語)

## English

Derive CLI command names. The reference is `typer.main.get_command_name`. Converts underscores to hyphens and lowercases ASCII function names.

From the workspace root

```sh
cargo run --locked -p typer-command-name
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"Build_HTTP_Server"}' \
  http://127.0.0.1:8294/command-name
```

Example response

```json
"build-http-server"
```

Use `BIND_ADDR` to set the listen address or call `typer_command_name::command_name` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port typer-command-name` to check this endpoint against Python.

[typer 0.29.3](https://pypi.org/project/typer/0.29.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CLIコマンド名を生成。Python原版の `typer.main.get_command_name` に対応します。ASCIIの関数名を小文字に変換し、アンダースコアをハイフンに置換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p typer-command-name
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"Build_HTTP_Server"}' \
  http://127.0.0.1:8294/command-name
```

応答例

```json
"build-http-server"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `typer_command_name::command_name` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port typer-command-name` を付けると単体で検証できます。

[typer 0.29.3](https://pypi.org/project/typer/0.29.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
