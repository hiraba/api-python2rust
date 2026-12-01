# attrs-boolean

[English](#english) · [日本語](#日本語)

## English

Convert configuration values to booleans. The reference is `attrs.converters.to_bool`. Accepts case-insensitive boolean tokens, JSON booleans and integers 0 or 1.

From the workspace root

```sh
cargo run --locked -p attrs-boolean
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"ON"}' \
  http://127.0.0.1:8144/to-bool
```

Example response

```json
true
```

Use `BIND_ADDR` to set the listen address or call `attrs_boolean::to_bool` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port attrs-boolean` to check this endpoint against Python.

[attrs 26.1.0](https://pypi.org/project/attrs/26.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

設定値を真偽値に変換。Python原版の `attrs.converters.to_bool` に対応します。大文字小文字を区別せず、真偽値を表す文字列、JSONの真偽値、整数0・1を受け付けます。

ワークスペースのルートで起動

```sh
cargo run --locked -p attrs-boolean
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"ON"}' \
  http://127.0.0.1:8144/to-bool
```

応答例

```json
true
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `attrs_boolean::to_bool` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port attrs-boolean` を付けると単体で検証できます。

[attrs 26.1.0](https://pypi.org/project/attrs/26.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
