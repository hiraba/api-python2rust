# inflection-underscore

[English](#english) · [日本語](#日本語)

## English

Convert class names and acronyms to snake case. The reference is `inflection.underscore`. Handles Unicode decimal digits, ASCII case boundaries, hyphens and Unicode lowercasing.

From the workspace root

```sh
cargo run --locked -p inflection-underscore
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"word":"HTTPServer2Port"}' \
  http://127.0.0.1:8062/underscore
```

Example response

```json
"http_server2_port"
```

Use `BIND_ADDR` to set the listen address or call `inflection_underscore::underscore` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port inflection-underscore` to check this endpoint against Python.

[inflection 0.5.1](https://pypi.org/project/inflection/0.5.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

クラス名・略語のスネークケース変換。Python原版の `inflection.underscore` に対応します。Unicodeの十進数字、ASCIIの大文字境界、ハイフン、Unicodeの小文字化に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p inflection-underscore
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"word":"HTTPServer2Port"}' \
  http://127.0.0.1:8062/underscore
```

応答例

```json
"http_server2_port"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `inflection_underscore::underscore` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port inflection-underscore` を付けると単体で検証できます。

[inflection 0.5.1](https://pypi.org/project/inflection/0.5.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
