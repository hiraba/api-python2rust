# pypinyin-tone-marks

[English](#english) · [日本語](#日本語)

## English

Place Mandarin tone diacritics. The reference is `pypinyin.contrib.tone_convert.tone3_to_tone`. Converts lowercase single-vowel-bearing syllables in numbered spelling, including iu, ui, ou and v for ü. Neutral tone uses 5 or no number.

From the workspace root

```sh
cargo run --locked -p pypinyin-tone-marks
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"syllables":["ni3","hao3","liu2","shui3","nv3"]}' \
  http://127.0.0.1:8399/tone-marks
```

Example response

```json
["nǐ","hǎo","liú","shuǐ","nǚ"]
```

Use `BIND_ADDR` to set the listen address or call `pypinyin_tone_marks::tone_marks` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port pypinyin-tone-marks` to check this endpoint against Python.

[pypinyin 0.55.0](https://pypi.org/project/pypinyin/0.55.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

拼音の声調数字を声調記号に変換。Python原版の `pypinyin.contrib.tone_convert.tone3_to_tone` に対応します。小文字の1音節についてiu・ui・ou・üを扱い、5または数字なしで軽声とします。

ワークスペースのルートで起動

```sh
cargo run --locked -p pypinyin-tone-marks
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"syllables":["ni3","hao3","liu2","shui3","nv3"]}' \
  http://127.0.0.1:8399/tone-marks
```

応答例

```json
["nǐ","hǎo","liú","shuǐ","nǚ"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pypinyin_tone_marks::tone_marks` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port pypinyin-tone-marks` を付けると単体で検証できます。

[pypinyin 0.55.0](https://pypi.org/project/pypinyin/0.55.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
