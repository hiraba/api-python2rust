# h3-cell-parent

[English](#english) · [日本語](#日本語)

## English

Find the parent of an H3 cell. The reference is `h3.cell_to_parent`. Validates a hexadecimal cell index and returns its ancestor at any resolution up to the current one.

From the workspace root

```sh
cargo run --locked -p h3-cell-parent
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"cell":"8928308280fffff","resolution":5}' \
  http://127.0.0.1:8347/cell-parent
```

Example response

```json
"85283083fffffff"
```

Use `BIND_ADDR` to set the listen address or call `h3_cell_parent::cell_parent` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port h3-cell-parent` to check this endpoint against Python.

[h3 4.5.1](https://pypi.org/project/h3/4.5.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

H3セルの親セルを求める。Python原版の `h3.cell_to_parent` に対応します。16進セルインデックスを検証し、現在以下の解像度の祖先を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p h3-cell-parent
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"cell":"8928308280fffff","resolution":5}' \
  http://127.0.0.1:8347/cell-parent
```

応答例

```json
"85283083fffffff"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `h3_cell_parent::cell_parent` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port h3-cell-parent` を付けると単体で検証できます。

[h3 4.5.1](https://pypi.org/project/h3/4.5.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
