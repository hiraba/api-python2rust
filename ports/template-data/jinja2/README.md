# jinja-batch

[English](#english) · [日本語](#日本語)

## English

Batch template data into rows with optional fill. `jinja2.filters.do_batch` is the Python reference. Group a JSON array with widths 1–4096. A non-null `fill_with` pads the final row. Additional serialized padding is limited to 1 MiB.

From the workspace root

```sh
cargo run --locked -p jinja-batch
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[1,2,3],"width":2,"fill_with":"–"}' \
  http://127.0.0.1:8031/batch
```

Example response

```json
[[1,2],[3,"–"]]
```

Use `BIND_ADDR` to change the listener or call `jinja_batch::batch` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port jinja-batch`.

[Jinja2 3.1.6](https://pypi.org/project/Jinja2/3.1.6/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

テンプレートのデータを指定列数で分割・補完。`jinja2.filters.do_batch` を移植しました。JSON配列を1〜4096の幅で分けます。`fill_with` がnull以外なら最終行を補完します。追加する補完値はシリアライズ後1 MiBまでです。

ワークスペースのルートから起動

```sh
cargo run --locked -p jinja-batch
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[1,2,3],"width":2,"fill_with":"–"}' \
  http://127.0.0.1:8031/batch
```

応答例

```json
[[1,2],[3,"–"]]
```

待受先は `BIND_ADDR` で変更できます。Rustからは `jinja_batch::batch` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port jinja-batch` で選択できます。

[Jinja2 3.1.6](https://pypi.org/project/Jinja2/3.1.6/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
