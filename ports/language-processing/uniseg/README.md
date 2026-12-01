# uniseg-graphemes

[English](#english) · [日本語](#日本語)

## English

Split text into grapheme clusters. The reference is `uniseg.graphemecluster.grapheme_clusters`. Uses Unicode 16 extended grapheme boundaries, including combining marks, flags and emoji ZWJ sequences.

From the workspace root

```sh
cargo run --locked -p uniseg-graphemes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"é🇯🇵👩‍💻茶"}' \
  http://127.0.0.1:8401/graphemes
```

Example response

```json
["é","🇯🇵","👩‍💻","茶"]
```

Use `BIND_ADDR` to set the listen address or call `uniseg_graphemes::graphemes` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port uniseg-graphemes` to check this endpoint against Python.

[uniseg 0.10.1](https://pypi.org/project/uniseg/0.10.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

書記素クラスタに分割。Python原版の `uniseg.graphemecluster.grapheme_clusters` に対応します。Unicode 16の拡張書記素境界に従い、結合文字・国旗・ZWJ絵文字を扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p uniseg-graphemes
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"é🇯🇵👩‍💻茶"}' \
  http://127.0.0.1:8401/graphemes
```

応答例

```json
["é","🇯🇵","👩‍💻","茶"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `uniseg_graphemes::graphemes` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port uniseg-graphemes` を付けると単体で検証できます。

[uniseg 0.10.1](https://pypi.org/project/uniseg/0.10.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
