# tifffile-transpose

[English](#english) · [日本語](#日本語)

## English

Reorder named image axes and insert singleton axes. The reference is `tifffile.transpose_axes`. Supply flat row-major integer data, its shape and unique ASCII axis letters. The target must contain every input axis and may add axes of size one. At most 16 axes.

From the workspace root

```sh
cargo run --locked -p tifffile-transpose
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[1,2,3,4,5,6],"shape":[2,3],"axes":"YX","target":"XYC"}' \
  http://127.0.0.1:8138/transpose
```

Example response

```json
{"shape":[3,2,1],"data":[1,4,2,5,3,6]}
```

Use `BIND_ADDR` to set the listen address or call `tifffile_transpose::transpose` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port tifffile-transpose` to check this endpoint against Python.

[tifffile 2026.11.26](https://pypi.org/project/tifffile/2026.11.26/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

画像の名前付き軸の並べ替えと単位軸の追加。Python原版の `tifffile.transpose_axes` に対応します。行優先の整数データと形状、一意なASCII英字の軸名を指定します。出力は入力軸をすべて含み、長さ1の軸を追加できます。最大16軸です。

ワークスペースのルートで起動

```sh
cargo run --locked -p tifffile-transpose
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[1,2,3,4,5,6],"shape":[2,3],"axes":"YX","target":"XYC"}' \
  http://127.0.0.1:8138/transpose
```

応答例

```json
{"shape":[3,2,1],"data":[1,4,2,5,3,6]}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tifffile_transpose::transpose` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port tifffile-transpose` を付けると単体で検証できます。

[tifffile 2026.11.26](https://pypi.org/project/tifffile/2026.11.26/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
