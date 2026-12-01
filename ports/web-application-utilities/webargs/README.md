# webargs-delimited-ints

[English](#english) · [日本語](#日本語)

## English

Parse a delimited list of integers. The reference is `webargs.fields.DelimitedList.deserialize`. Accepts a nonempty delimiter, signed decimal tokens and surrounding ASCII whitespace. An empty string yields an empty list.

From the workspace root

```sh
cargo run --locked -p webargs-delimited-ints
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"1; -2; 003","delimiter":";"}' \
  http://127.0.0.1:8367/delimited-ints
```

Example response

```json
[1,-2,3]
```

Use `BIND_ADDR` to set the listen address or call `webargs_delimited_ints::delimited_ints` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port webargs-delimited-ints` to check this endpoint against Python.

[webargs 8.7.1](https://pypi.org/project/webargs/8.7.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

区切り文字付き整数列を解析。Python原版の `webargs.fields.DelimitedList.deserialize` に対応します。空でない区切り文字、符号付き10進整数と周囲の空白を扱い、空文字列は空リストにします。

ワークスペースのルートで起動

```sh
cargo run --locked -p webargs-delimited-ints
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"1; -2; 003","delimiter":";"}' \
  http://127.0.0.1:8367/delimited-ints
```

応答例

```json
[1,-2,3]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `webargs_delimited_ints::delimited_ints` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port webargs-delimited-ints` を付けると単体で検証できます。

[webargs 8.7.1](https://pypi.org/project/webargs/8.7.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
