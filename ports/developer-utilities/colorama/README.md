# colorama-ansi-style

[English](#english) · [日本語](#日本語)

## English

Style terminal text with ANSI colors. The reference is `colorama.Fore / Back / Style`. Accepts the eight basic foreground and background names, optionally applies BRIGHT, and appends RESET_ALL.

From the workspace root

```sh
cargo run --locked -p colorama-ansi-style
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"OK","foreground":"green","background":"black","bright":true}' \
  http://127.0.0.1:8303/ansi-style
```

Example response

```json
"\u001b[1m\u001b[32m\u001b[40mOK\u001b[0m"
```

Use `BIND_ADDR` to set the listen address or call `colorama_ansi_style::ansi_style` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port colorama-ansi-style` to check this endpoint against Python.

[colorama 0.4.6](https://pypi.org/project/colorama/0.4.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

端末テキストに色を付ける。Python原版の `colorama.Fore / Back / Style` に対応します。標準8色の前景色と背景色、任意の太字を適用し、末尾でスタイルをリセットします。

ワークスペースのルートで起動

```sh
cargo run --locked -p colorama-ansi-style
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"OK","foreground":"green","background":"black","bright":true}' \
  http://127.0.0.1:8303/ansi-style
```

応答例

```json
"\u001b[1m\u001b[32m\u001b[40mOK\u001b[0m"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `colorama_ansi_style::ansi_style` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port colorama-ansi-style` を付けると単体で検証できます。

[colorama 0.4.6](https://pypi.org/project/colorama/0.4.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
