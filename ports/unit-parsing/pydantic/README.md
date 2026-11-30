# pydantic-bytes

[English](#english) · [日本語](#日本語)

## English

Parse decimal and binary byte or bit quantities. `pydantic.ByteSize` is the Python reference. Accept nonnegative integers and ASCII decimal strings with standard SI or IEC units. Bit units are converted to bytes, fractions truncate, and results must fit i64. Examples include 1.5 MiB, 10 kbit and 500 B.

From the workspace root

```sh
cargo run --locked -p pydantic-bytes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"1.5 MiB"}' \
  http://127.0.0.1:8034/parse-bytes
```

Example response

```json
1572864
```

Use `BIND_ADDR` to change the listener or call `pydantic_bytes::parse_bytes` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port pydantic-bytes`.

[pydantic 2.14.4](https://pypi.org/project/pydantic/2.14.4/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

十進・二進単位のバイト数とビット数を変換。`pydantic.ByteSize` を移植しました。非負整数またはSI・IEC単位を持つASCIIの十進文字列を指定します。ビットをバイトに換算し、小数部分を切り捨てます。出力はi64の範囲です。

ワークスペースのルートから起動

```sh
cargo run --locked -p pydantic-bytes
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"1.5 MiB"}' \
  http://127.0.0.1:8034/parse-bytes
```

応答例

```json
1572864
```

待受先は `BIND_ADDR` で変更できます。Rustからは `pydantic_bytes::parse_bytes` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port pydantic-bytes` で選択できます。

[pydantic 2.14.4](https://pypi.org/project/pydantic/2.14.4/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
