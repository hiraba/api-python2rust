# humanize-ordinal

[English](#english) · [日本語](#日本語)

## English

Format English ordinal numbers. The reference is `humanize.ordinal`. Uses the default English locale and signed 64-bit integers. Negative inputs follow Python modulo rules.

From the workspace root

```sh
cargo run --locked -p humanize-ordinal
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":102}' \
  http://127.0.0.1:8061/ordinal
```

Example response

```json
"102nd"
```

Use `BIND_ADDR` to set the listen address or call `humanize_ordinal::ordinal` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port humanize-ordinal` to check this endpoint against Python.

[humanize 4.17.0](https://pypi.org/project/humanize/4.17.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

英語の序数表記。Python原版の `humanize.ordinal` に対応します。英語の既定ロケールと符号付き64ビット整数を扱います。負数にはPythonの剰余規則を適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p humanize-ordinal
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":102}' \
  http://127.0.0.1:8061/ordinal
```

応答例

```json
"102nd"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `humanize_ordinal::ordinal` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port humanize-ordinal` を付けると単体で検証できます。

[humanize 4.17.0](https://pypi.org/project/humanize/4.17.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
