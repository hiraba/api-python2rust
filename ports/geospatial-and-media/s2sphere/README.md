# s2sphere-cell-token

[English](#english) · [日本語](#日本語)

## English

Build a hierarchical S2 cell token. The reference is `s2sphere.CellId.from_face_pos_level / to_token`. Uses a cube face, 61-bit Hilbert position supplied as a decimal string, and a level from 0 to 30.

From the workspace root

```sh
cargo run --locked -p s2sphere-cell-token
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"face":2,"position":"123456789","level":17}' \
  http://127.0.0.1:8348/cell-token
```

Example response

```json
"4000000004"
```

Use `BIND_ADDR` to set the listen address or call `s2sphere_cell_token::cell_token` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port s2sphere-cell-token` to check this endpoint against Python.

[s2sphere 0.2.5](https://pypi.org/project/s2sphere/0.2.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

階層的なS2セルのトークンを生成。Python原版の `s2sphere.CellId.from_face_pos_level / to_token` に対応します。立方体の面、10進文字列の61ビットHilbert位置、0〜30のレベルを受け取ります。

ワークスペースのルートで起動

```sh
cargo run --locked -p s2sphere-cell-token
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"face":2,"position":"123456789","level":17}' \
  http://127.0.0.1:8348/cell-token
```

応答例

```json
"4000000004"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `s2sphere_cell_token::cell_token` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port s2sphere-cell-token` を付けると単体で検証できます。

[s2sphere 0.2.5](https://pypi.org/project/s2sphere/0.2.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
