# nbconvert-strip-ansi

[English](#english) · [日本語](#日本語)

## English

Strip ANSI control sequences from captured output. The reference is `nbconvert.filters.ansi.strip_ansi`. Removes CSI sequences matched by the notebook export filter while retaining surrounding Unicode text and newlines.

From the workspace root

```sh
cargo run --locked -p nbconvert-strip-ansi
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"\u001b[31mError\u001b[0m\n完了"}' \
  http://127.0.0.1:8117/strip-ansi
```

Example response

```json
"Error\n完了"
```

Use `BIND_ADDR` to set the listen address or call `nbconvert_strip_ansi::strip_ansi` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port nbconvert-strip-ansi` to check this endpoint against Python.

[nbconvert 7.17.2](https://pypi.org/project/nbconvert/7.17.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

出力ログからANSI制御シーケンスを除去。Python原版の `nbconvert.filters.ansi.strip_ansi` に対応します。ノートブック書き出しフィルターの規則に合うCSIシーケンスを除き、日本語や改行を保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p nbconvert-strip-ansi
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"\u001b[31mError\u001b[0m\n完了"}' \
  http://127.0.0.1:8117/strip-ansi
```

応答例

```json
"Error\n完了"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `nbconvert_strip_ansi::strip_ansi` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port nbconvert-strip-ansi` を付けると単体で検証できます。

[nbconvert 7.17.2](https://pypi.org/project/nbconvert/7.17.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
