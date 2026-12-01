# terminaltables-ascii

[English](#english) · [日本語](#日本語)

## English

Render an ASCII table with a heading row. The reference is `terminaltables.AsciiTable.table`. Renders rectangular tables of printable single-line ASCII cells, left aligned with default borders. The first row is the heading. Output is limited to four million bytes.

From the workspace root

```sh
cargo run --locked -p terminaltables-ascii
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[["name","n"],["Ada","3"]]}' \
  http://127.0.0.1:8216/ascii-table
```

Example response

```json
"+------+---+\n| name | n |\n+------+---+\n| Ada  | 3 |\n+------+---+"
```

Use `BIND_ADDR` to set the listen address or call `terminaltables_ascii::ascii_table` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port terminaltables-ascii` to check this endpoint against Python.

[terminaltables 3.1.10](https://pypi.org/project/terminaltables/3.1.10/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

見出し行を持つASCII表を描画。Python原版の `terminaltables.AsciiTable.table` に対応します。表示可能な1行のASCII文字列からなる矩形の表を左寄せで描画します。先頭行を見出しとし、出力は400万バイトまでです。

ワークスペースのルートで起動

```sh
cargo run --locked -p terminaltables-ascii
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[["name","n"],["Ada","3"]]}' \
  http://127.0.0.1:8216/ascii-table
```

応答例

```json
"+------+---+\n| name | n |\n+------+---+\n| Ada  | 3 |\n+------+---+"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `terminaltables_ascii::ascii_table` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port terminaltables-ascii` を付けると単体で検証できます。

[terminaltables 3.1.10](https://pypi.org/project/terminaltables/3.1.10/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
