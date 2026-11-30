# tabulate-tsv

[English](#english) · [日本語](#日本語)

## English

Render TSV tables from string rows. The reference is `tabulate.tabulate`. Uses tsv with number parsing and alignment disabled. Rows must be rectangular. Cells accept printable ASCII and spaces.

From the workspace root

```sh
cargo run --locked -p tabulate-tsv
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[["name","qty"],["tea","02"]]}' \
  http://127.0.0.1:8063/render
```

Example response

```json
"name\tqty\ntea\t02"
```

Use `BIND_ADDR` to set the listen address or call `tabulate_tsv::render` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port tabulate-tsv` to check this endpoint against Python.

[tabulate 0.10.0](https://pypi.org/project/tabulate/0.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

文字列表からTSVを生成。Python原版の `tabulate.tabulate` に対応します。数値推定と整列を無効にしたtsv形式です。全行の列数をそろえ、セルは空白を含む表示可能なASCIIで指定します。

ワークスペースのルートで起動

```sh
cargo run --locked -p tabulate-tsv
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rows":[["name","qty"],["tea","02"]]}' \
  http://127.0.0.1:8063/render
```

応答例

```json
"name\tqty\ntea\t02"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tabulate_tsv::render` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port tabulate-tsv` を付けると単体で検証できます。

[tabulate 0.10.0](https://pypi.org/project/tabulate/0.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
