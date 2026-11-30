# sqlglot-identifiers

[English](#english) · [日本語](#日本語)

## English

Quote multipart SQL identifiers by dialect. The reference is `sqlglot.exp.to_identifier`. Each array element is a literal nonempty identifier, including embedded quote characters. Supports PostgreSQL, MySQL and T-SQL.

From the workspace root

```sh
cargo run --locked -p sqlglot-identifiers
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"parts":["sales","order details"],"dialect":"postgres"}' \
  http://127.0.0.1:8092/quote-name
```

Example response

```json
"\"sales\".\"order details\""
```

Use `BIND_ADDR` to set the listen address or call `sqlglot_identifiers::quote_name` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port sqlglot-identifiers` to check this endpoint against Python.

[sqlglot 30.35.0](https://pypi.org/project/sqlglot/30.35.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

方言別にSQL識別子を引用。Python原版の `sqlglot.exp.to_identifier` に対応します。配列の各要素を空でない識別子として扱い、引用記号もエスケープします。PostgreSQL・MySQL・T-SQLに対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p sqlglot-identifiers
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"parts":["sales","order details"],"dialect":"postgres"}' \
  http://127.0.0.1:8092/quote-name
```

応答例

```json
"\"sales\".\"order details\""
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sqlglot_identifiers::quote_name` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port sqlglot-identifiers` を付けると単体で検証できます。

[sqlglot 30.35.0](https://pypi.org/project/sqlglot/30.35.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
