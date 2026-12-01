# jsonref-local-alias

[English](#english) · [日本語](#日本語)

## English

Resolve local JSON aliases. The reference is `jsonref.replace_refs`. Follows chains of local references into a named definitions map, returning a scalar leaf. Supports RFC 6901 escapes in a key.

From the workspace root

```sh
cargo run --locked -p jsonref-local-alias
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"definitions":{"cup":{"$ref":"#/definitions/tea~1name"},"tea/name":"sencha"},"key":"cup"}' \
  http://127.0.0.1:8363/local-alias
```

Example response

```json
"sencha"
```

Use `BIND_ADDR` to set the listen address or call `jsonref_local_alias::local_alias` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port jsonref-local-alias` to check this endpoint against Python.

[jsonref 1.1.0](https://pypi.org/project/jsonref/1.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ローカルJSON参照を解決。Python原版の `jsonref.replace_refs` に対応します。definitionsマップ内の参照をスカラー値までたどり、キーのRFC 6901エスケープに対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p jsonref-local-alias
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"definitions":{"cup":{"$ref":"#/definitions/tea~1name"},"tea/name":"sencha"},"key":"cup"}' \
  http://127.0.0.1:8363/local-alias
```

応答例

```json
"sencha"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `jsonref_local_alias::local_alias` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port jsonref-local-alias` を付けると単体で検証できます。

[jsonref 1.1.0](https://pypi.org/project/jsonref/1.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
