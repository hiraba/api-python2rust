# wordninja-segment-words

[English](#english) · [日本語](#日本語)

## English

Segment joined English words. The reference is `wordninja.LanguageModel.split`. Uses a supplied ranked lowercase vocabulary and the upstream dynamic-programming cost. Accepts ASCII alphabetic input and returns original casing.

From the workspace root

```sh
cargo run --locked -p wordninja-segment-words
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"vocabulary":["green","tea","hot","a"],"text":"HotGreenTea"}' \
  http://127.0.0.1:8395/segment-words
```

Example response

```json
["Hot","Green","Tea"]
```

Use `BIND_ADDR` to set the listen address or call `wordninja_segment_words::segment_words` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port wordninja-segment-words` to check this endpoint against Python.

[wordninja 2.0.0](https://pypi.org/project/wordninja/2.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

連結した英単語を分割。Python原版の `wordninja.LanguageModel.split` に対応します。順位付きの小文字語彙から原版と同じコストを計算し、ASCII英字の入力を元の大文字小文字のまま分割します。

ワークスペースのルートで起動

```sh
cargo run --locked -p wordninja-segment-words
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"vocabulary":["green","tea","hot","a"],"text":"HotGreenTea"}' \
  http://127.0.0.1:8395/segment-words
```

応答例

```json
["Hot","Green","Tea"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `wordninja_segment_words::segment_words` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port wordninja-segment-words` を付けると単体で検証できます。

[wordninja 2.0.0](https://pypi.org/project/wordninja/2.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
