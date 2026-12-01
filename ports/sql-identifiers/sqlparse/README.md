# sqlparse-identifier

[English](#english) · [日本語](#日本語)

## English

Extract names from a quoted SQL identifier. The reference is `sqlparse.sql.Identifier.get_real_name, get_parent_name and get_alias`. Supports one double-quoted name or a qualified pair, optionally followed by AS and a double-quoted alias. Returns real name, parent and alias.

From the workspace root

```sh
cargo run --locked -p sqlparse-identifier
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"identifier":"\"sales\".\"Order Items\" AS \"orders\""}' \
  http://127.0.0.1:8182/identifier-names
```

Example response

```json
["Order Items","sales","orders"]
```

Use `BIND_ADDR` to set the listen address or call `sqlparse_identifier::identifier_names` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port sqlparse-identifier` to check this endpoint against Python.

[sqlparse 0.6.1](https://pypi.org/project/sqlparse/0.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

引用されたSQL識別子から実名・親名・別名を抽出。Python原版の `sqlparse.sql.Identifier.get_real_name, get_parent_name and get_alias` に対応します。二重引用符付きの名前または修飾名と、任意のAS別名に対応し、実名・親名・別名を順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p sqlparse-identifier
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"identifier":"\"sales\".\"Order Items\" AS \"orders\""}' \
  http://127.0.0.1:8182/identifier-names
```

応答例

```json
["Order Items","sales","orders"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sqlparse_identifier::identifier_names` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port sqlparse-identifier` を付けると単体で検証できます。

[sqlparse 0.6.1](https://pypi.org/project/sqlparse/0.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
