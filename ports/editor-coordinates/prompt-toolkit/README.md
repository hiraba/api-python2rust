# prompt-toolkit-position

[English](#english) · [日本語](#日本語)

## English

Locate a text cursor by Unicode character offset. The reference is `prompt_toolkit.document.Document.translate_index_to_position`. Returns zero-based row and column for offsets through end of text. A newline advances the row and a tab counts as one character.

From the workspace root

```sh
cargo run --locked -p prompt-toolkit-position
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"π\n日本","index":3}' \
  http://127.0.0.1:8149/cursor-position
```

Example response

```json
[1,1]
```

Use `BIND_ADDR` to set the listen address or call `prompt_toolkit_position::cursor_position` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port prompt-toolkit-position` to check this endpoint against Python.

[prompt-toolkit 3.0.53](https://pypi.org/project/prompt-toolkit/3.0.53/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Unicode文字位置からカーソルの行と列を求める。Python原版の `prompt_toolkit.document.Document.translate_index_to_position` に対応します。テキスト末尾までの文字位置を0始まりの行・列に変換します。改行で行が進み、タブは1文字です。

ワークスペースのルートで起動

```sh
cargo run --locked -p prompt-toolkit-position
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"π\n日本","index":3}' \
  http://127.0.0.1:8149/cursor-position
```

応答例

```json
[1,1]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `prompt_toolkit_position::cursor_position` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port prompt-toolkit-position` を付けると単体で検証できます。

[prompt-toolkit 3.0.53](https://pypi.org/project/prompt-toolkit/3.0.53/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
