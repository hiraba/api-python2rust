# trimesh-triangle-area

[English](#english) · [日本語](#日本語)

## English

Measure areas of 3D mesh triangles. The reference is `trimesh.triangles.area`. Accepts triples of Cartesian 3D vertices and returns the area of each triangle, including zero for collinear vertices.

From the workspace root

```sh
cargo run --locked -p trimesh-triangle-area
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"triangles":[[[0,0,0],[3,0,0],[0,4,0]]]}' \
  http://127.0.0.1:8201/triangle-areas
```

Example response

```json
[6.0]
```

Use `BIND_ADDR` to set the listen address or call `trimesh_triangle_area::triangle_areas` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port trimesh-triangle-area` to check this endpoint against Python.

[trimesh 5.2.2](https://pypi.org/project/trimesh/5.2.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

3次元メッシュの三角形面積を求める。Python原版の `trimesh.triangles.area` に対応します。各三角形の3頂点の直交座標から面積を返します。頂点が一直線上にある場合の面積は0です。

ワークスペースのルートで起動

```sh
cargo run --locked -p trimesh-triangle-area
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"triangles":[[[0,0,0],[3,0,0],[0,4,0]]]}' \
  http://127.0.0.1:8201/triangle-areas
```

応答例

```json
[6.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `trimesh_triangle_area::triangle_areas` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port trimesh-triangle-area` を付けると単体で検証できます。

[trimesh 5.2.2](https://pypi.org/project/trimesh/5.2.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
