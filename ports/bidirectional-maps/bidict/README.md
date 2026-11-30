# bidict-inverse

[English](#english) · [日本語](#日本語)

## English

Invert one-to-one string mappings. The reference is `bidict.bidict.inverse`. Accepts a JSON object of string values. Duplicate values produce a validation error.

From the workspace root

```sh
cargo run --locked -p bidict-inverse
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"mapping":{"de":"Berlin","jp":"Tokyo"}}' \
  http://127.0.0.1:8074/inverse
```

Example response

```json
{"Berlin":"de","Tokyo":"jp"}
```

Use `BIND_ADDR` to set the listen address or call `bidict_inverse::inverse` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port bidict-inverse` to check this endpoint against Python.

[bidict 0.24.1](https://pypi.org/project/bidict/0.24.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

一対一の文字列マップの逆引き。Python原版の `bidict.bidict.inverse` に対応します。値が文字列のJSONオブジェクトを受け付けます。値が重複する場合はエラーを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p bidict-inverse
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"mapping":{"de":"Berlin","jp":"Tokyo"}}' \
  http://127.0.0.1:8074/inverse
```

応答例

```json
{"Berlin":"de","Tokyo":"jp"}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bidict_inverse::inverse` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port bidict-inverse` を付けると単体で検証できます。

[bidict 0.24.1](https://pypi.org/project/bidict/0.24.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
