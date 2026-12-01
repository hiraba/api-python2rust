# decouple-csv

[English](#english) · [日本語](#日本語)

## English

Parse delimited configuration lists. The reference is `decouple.Csv`. Parses a single line with comma, semicolon or pipe delimiters, shell-style quoting and escaping, and unquoted # comments. A null input gives an empty list.

From the workspace root

```sh
cargo run --locked -p decouple-csv
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"one,\"two,three\", four","delimiter":","}' \
  http://127.0.0.1:8177/parse-list
```

Example response

```json
["one","two,three","four"]
```

Use `BIND_ADDR` to set the listen address or call `decouple_csv::parse_list` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port decouple-csv` to check this endpoint against Python.

[python-decouple 3.8](https://pypi.org/project/python-decouple/3.8/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

区切り文字付きの設定値をリストに変換。Python原版の `decouple.Csv` に対応します。カンマ・セミコロン・縦棒区切りの1行を解析し、引用符・エスケープ・引用符外の#コメントを扱います。nullでは空リストを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p decouple-csv
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"one,\"two,three\", four","delimiter":","}' \
  http://127.0.0.1:8177/parse-list
```

応答例

```json
["one","two,three","four"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `decouple_csv::parse_list` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port decouple-csv` を付けると単体で検証できます。

[python-decouple 3.8](https://pypi.org/project/python-decouple/3.8/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
