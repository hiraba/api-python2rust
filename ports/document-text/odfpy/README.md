# odfpy-paragraph-text

[English](#english) · [日本語](#日本語)

## English

Extract plain text from OpenDocument paragraph runs. The reference is `odf.teletype.extractText`. Supports ordered text, tab, line-break and counted space runs. Space runs accept up to one million output bytes per paragraph.

From the workspace root

```sh
cargo run --locked -p odfpy-paragraph-text
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"runs":[{"text":"A"},{"spaces":3},"tab",{"text":"B"},"break"]}' \
  http://127.0.0.1:8256/paragraph-text
```

Example response

```json
"A   \tB\n"
```

Use `BIND_ADDR` to set the listen address or call `odfpy_paragraph_text::paragraph_text` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port odfpy-paragraph-text` to check this endpoint against Python.

[odfpy 1.4.1](https://pypi.org/project/odfpy/1.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

OpenDocument段落のテキストを抽出。Python原版の `odf.teletype.extractText` に対応します。文字列・タブ・改行・連続空白を受け取り、段落の出力は100万バイトまでです。

ワークスペースのルートで起動

```sh
cargo run --locked -p odfpy-paragraph-text
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"runs":[{"text":"A"},{"spaces":3},"tab",{"text":"B"},"break"]}' \
  http://127.0.0.1:8256/paragraph-text
```

応答例

```json
"A   \tB\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `odfpy_paragraph_text::paragraph_text` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port odfpy-paragraph-text` を付けると単体で検証できます。

[odfpy 1.4.1](https://pypi.org/project/odfpy/1.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
