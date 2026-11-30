# docx-run-content

[English](#english) · [日本語](#日本語)

## English

Convert text into WordprocessingML run content. The reference is `docx.text.run.Run.text`. Returns ordered [local tag, text] pairs for w:t, w:tab and w:br. Each CR or LF creates one line break. Accepts XML 1.0 text characters.

From the workspace root

```sh
cargo run --locked -p docx-run-content
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"担当\tA\n完了"}' \
  http://127.0.0.1:8136/run-content
```

Example response

```json
[["t","担当"],["tab",""],["t","A"],["br",""],["t","完了"]]
```

Use `BIND_ADDR` to set the listen address or call `docx_run_content::run_content` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port docx-run-content` to check this endpoint against Python.

[python-docx 1.2.0](https://pypi.org/project/python-docx/1.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

テキストをWordのランの構成要素に変換。Python原版の `docx.text.run.Run.text` に対応します。w:t・w:tab・w:brに対応する[ローカル名, テキスト]の組を順番に返します。CRとLFはそれぞれ1個の改行になります。XML 1.0で有効な文字を扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p docx-run-content
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"担当\tA\n完了"}' \
  http://127.0.0.1:8136/run-content
```

応答例

```json
[["t","担当"],["tab",""],["t","A"],["br",""],["t","完了"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `docx_run_content::run_content` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port docx-run-content` を付けると単体で検証できます。

[python-docx 1.2.0](https://pypi.org/project/python-docx/1.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
