# pygments-diff

[English](#english) · [日本語](#日本語)

## English

Tokenize lines of unified and context diffs. The reference is `pygments.lexers.diff.DiffLexer.get_tokens_unprocessed`. Each input string is one line without a line terminator. Returns token type and text pairs, including the appended LF after each line.

From the workspace root

```sh
cargo run --locked -p pygments-diff
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lines":["@@ -1 +1 @@","-old","+new"]}' \
  http://127.0.0.1:8064/tokenize
```

Example response

```json
[["Token.Generic.Subheading","@@ -1 +1 @@"],["Token.Text.Whitespace","\n"],["Token.Generic.Deleted","-old"],["Token.Text.Whitespace","\n"],["Token.Generic.Inserted","+new"],["Token.Text.Whitespace","\n"]]
```

Use `BIND_ADDR` to set the listen address or call `pygments_diff::tokenize` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port pygments-diff` to check this endpoint against Python.

[Pygments 2.21.0](https://pypi.org/project/Pygments/2.21.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

差分行を構文トークンに分類。Python原版の `pygments.lexers.diff.DiffLexer.get_tokens_unprocessed` に対応します。各入力文字列は改行を含まない1行です。各行の末尾にLFを補い、トークン型とテキストのペアを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pygments-diff
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lines":["@@ -1 +1 @@","-old","+new"]}' \
  http://127.0.0.1:8064/tokenize
```

応答例

```json
[["Token.Generic.Subheading","@@ -1 +1 @@"],["Token.Text.Whitespace","\n"],["Token.Generic.Deleted","-old"],["Token.Text.Whitespace","\n"],["Token.Generic.Inserted","+new"],["Token.Text.Whitespace","\n"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pygments_diff::tokenize` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port pygments-diff` を付けると単体で検証できます。

[Pygments 2.21.0](https://pypi.org/project/Pygments/2.21.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
