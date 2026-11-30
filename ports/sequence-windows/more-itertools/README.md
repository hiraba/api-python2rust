# more-itertools-window

[English](#english) · [日本語](#日本語)

## English

Slide padded windows with configurable width and step. `more_itertools.windowed` is the Python reference. Provide a JSON array, positive step, width n (1–4096) and optional fillvalue. Output is limited to 100,000 slots and 4 MiB of serialized item content. Empty input produces no windows.

From the workspace root

```sh
cargo run --locked -p more-itertools-window
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[1,2,3,4],"n":3,"step":2}' \
  http://127.0.0.1:8048/windowed
```

Example response

```json
[[1,2,3],[3,4,null]]
```

Use `BIND_ADDR` to change the listener or call `more_itertools_window::windowed` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port more-itertools-window`.

[more-itertools 11.2.1](https://pypi.org/project/more-itertools/11.2.1/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

幅・ステップ・補完値を指定して移動窓を生成。`more_itertools.windowed` を移植しました。JSON配列、正のstep、幅n（1〜4096）、任意のfillvalueを指定します。出力は延べ100,000要素・要素のJSON合計4 MiBまでです。空の入力に対する結果は空配列です。

ワークスペースのルートから起動

```sh
cargo run --locked -p more-itertools-window
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[1,2,3,4],"n":3,"step":2}' \
  http://127.0.0.1:8048/windowed
```

応答例

```json
[[1,2,3],[3,4,null]]
```

待受先は `BIND_ADDR` で変更できます。Rustからは `more_itertools_window::windowed` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port more-itertools-window` で選択できます。

[more-itertools 11.2.1](https://pypi.org/project/more-itertools/11.2.1/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
