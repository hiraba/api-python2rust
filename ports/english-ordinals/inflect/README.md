# inflect-ordinal

[English](#english) · [日本語](#日本語)

## English

Format integer English ordinals. The reference is `inflect.engine.ordinal`. Supports signed 64-bit integers including negative ordinals and the 11th–13th exceptions.

From the workspace root

```sh
cargo run --locked -p inflect-ordinal
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"number":122}' \
  http://127.0.0.1:8159/ordinal
```

Example response

```json
"122nd"
```

Use `BIND_ADDR` to set the listen address or call `inflect_ordinal::ordinal` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port inflect-ordinal` to check this endpoint against Python.

[inflect 7.6.0](https://pypi.org/project/inflect/7.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

整数を英語の序数に変換。Python原版の `inflect.engine.ordinal` に対応します。負数を含む符号付き64ビット整数を受け付け、11〜13で終わる場合の接尾辞も処理します。

ワークスペースのルートで起動

```sh
cargo run --locked -p inflect-ordinal
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"number":122}' \
  http://127.0.0.1:8159/ordinal
```

応答例

```json
"122nd"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `inflect_ordinal::ordinal` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port inflect-ordinal` を付けると単体で検証できます。

[inflect 7.6.0](https://pypi.org/project/inflect/7.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
