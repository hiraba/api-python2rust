# click-int-range

[English](#english) · [日本語](#日本語)

## English

Validate or clamp integer CLI values with open or closed bounds. `click.IntRange.convert` is the Python reference. Accept an i64 or its signed decimal text. min_open/max_open shift integer boundaries inward, and clamp optionally moves out-of-range values to the nearest bound. Empty ranges return 422.

From the workspace root

```sh
cargo run --locked -p click-int-range
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":12,"min":0,"max":10,"clamp":true}' \
  http://127.0.0.1:8042/convert
```

Example response

```json
10
```

Use `BIND_ADDR` to change the listener or call `click_int_range::convert` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port click-int-range`.

[click 8.5.1](https://pypi.org/project/click/8.5.1/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

開区間・閉区間でCLI整数を検証・丸め込み。`click.IntRange.convert` を移植しました。i64または符号付き十進文字列を受け取ります。min_open・max_openで端を除き、clampで範囲外の値を最も近い端へ寄せます。空の範囲は422です。

ワークスペースのルートから起動

```sh
cargo run --locked -p click-int-range
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":12,"min":0,"max":10,"clamp":true}' \
  http://127.0.0.1:8042/convert
```

応答例

```json
10
```

待受先は `BIND_ADDR` で変更できます。Rustからは `click_int_range::convert` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port click-int-range` で選択できます。

[click 8.5.1](https://pypi.org/project/click/8.5.1/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
