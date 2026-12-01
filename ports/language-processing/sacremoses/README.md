# sacremoses-remove-controls

[English](#english) · [日本語](#日本語)

## English

Remove Unicode category C characters. The reference is `sacremoses.MosesPunctNormalizer.remove_control_chars`. Removes control, format, private-use and unassigned characters for text normalization.

From the workspace root

```sh
cargo run --locked -p sacremoses-remove-controls
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"A\u0000B​雪\tC"}' \
  http://127.0.0.1:8403/remove-controls
```

Example response

```json
"AB雪C"
```

Use `BIND_ADDR` to set the listen address or call `sacremoses_remove_controls::remove_controls` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port sacremoses-remove-controls` to check this endpoint against Python.

[sacremoses 0.2.0](https://pypi.org/project/sacremoses/0.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

UnicodeのカテゴリC文字を除去。Python原版の `sacremoses.MosesPunctNormalizer.remove_control_chars` に対応します。テキスト正規化のため、制御文字・書式文字・私用領域などを取り除きます。

ワークスペースのルートで起動

```sh
cargo run --locked -p sacremoses-remove-controls
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"A\u0000B​雪\tC"}' \
  http://127.0.0.1:8403/remove-controls
```

応答例

```json
"AB雪C"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sacremoses_remove_controls::remove_controls` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port sacremoses-remove-controls` を付けると単体で検証できます。

[sacremoses 0.2.0](https://pypi.org/project/sacremoses/0.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
