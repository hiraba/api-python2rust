# prettytable-csv-export

[English](#english) · [日本語](#日本語)

## English

Export a table to CSV. The reference is `prettytable.PrettyTable.get_csv_string`. Includes the supplied column names and emits CRLF records with standard CSV quoting.

From the workspace root

```sh
cargo run --locked -p prettytable-csv-export
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"headers":["Item","Note"],"rows":[["tea","iced, \"cold\""]]}' \
  http://127.0.0.1:8301/csv-export
```

Example response

```json
"Item,Note\r\ntea,\"iced, \"\"cold\"\"\"\r\n"
```

Use `BIND_ADDR` to set the listen address or call `prettytable_csv_export::csv_export` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port prettytable-csv-export` to check this endpoint against Python.

[prettytable 3.19.0](https://pypi.org/project/prettytable/3.19.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

表をCSVに出力。Python原版の `prettytable.PrettyTable.get_csv_string` に対応します。指定した見出しを含め、カンマ・引用符・改行をCSV形式でエスケープし、各行をCRLFで終えます。

ワークスペースのルートで起動

```sh
cargo run --locked -p prettytable-csv-export
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"headers":["Item","Note"],"rows":[["tea","iced, \"cold\""]]}' \
  http://127.0.0.1:8301/csv-export
```

応答例

```json
"Item,Note\r\ntea,\"iced, \"\"cold\"\"\"\r\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `prettytable_csv_export::csv_export` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port prettytable-csv-export` を付けると単体で検証できます。

[prettytable 3.19.0](https://pypi.org/project/prettytable/3.19.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
