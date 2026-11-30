# ipywidgets-range

[English](#english) · [日本語](#日本語)

## English

Validate and clamp integer slider intervals. The reference is `ipywidgets.IntRangeSlider.value`. Sets an ordered pair on a slider with fixed inclusive i64 limits. Reversed limits or endpoints are rejected.

From the workspace root

```sh
cargo run --locked -p ipywidgets-range
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"min":-4,"max":12,"value":[-6,8]}' \
  http://127.0.0.1:8115/bounded-range
```

Example response

```json
[-4,8]
```

Use `BIND_ADDR` to set the listen address or call `ipywidgets_range::bounded_range` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port ipywidgets-range` to check this endpoint against Python.

[ipywidgets 8.1.9](https://pypi.org/project/ipywidgets/8.1.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

整数範囲スライダーの値を検証・補正。Python原版の `ipywidgets.IntRangeSlider.value` に対応します。符号付き64ビット整数の上下限を持つスライダーに区間を設定します。上下限・区間の逆転はエラーになります。

ワークスペースのルートで起動

```sh
cargo run --locked -p ipywidgets-range
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"min":-4,"max":12,"value":[-6,8]}' \
  http://127.0.0.1:8115/bounded-range
```

応答例

```json
[-4,8]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `ipywidgets_range::bounded_range` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port ipywidgets-range` を付けると単体で検証できます。

[ipywidgets 8.1.9](https://pypi.org/project/ipywidgets/8.1.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
