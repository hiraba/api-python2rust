# skfuzzy-triangle

[English](#english) · [日本語](#日本語)

## English

Evaluate triangular fuzzy membership. The reference is `skfuzzy.trimf`. Evaluates ordered vertices a ≤ b ≤ c on supplied samples, including vertical sides and a single-point triangle.

From the workspace root

```sh
cargo run --locked -p skfuzzy-triangle
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"vertices":[0,2,4],"samples":[0,1,2,3,4]}' \
  http://127.0.0.1:8228/membership
```

Example response

```json
[0.0,0.5,1.0,0.5,0.0]
```

Use `BIND_ADDR` to set the listen address or call `skfuzzy_triangle::membership` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port skfuzzy-triangle` to check this endpoint against Python.

[scikit-fuzzy 0.5.0](https://pypi.org/project/scikit-fuzzy/0.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

三角形のファジー所属度を計算。Python原版の `skfuzzy.trimf` に対応します。a ≤ b ≤ cの頂点とサンプル値に対する所属度を返します。垂直な辺と1点に縮退する三角形にも対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p skfuzzy-triangle
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"vertices":[0,2,4],"samples":[0,1,2,3,4]}' \
  http://127.0.0.1:8228/membership
```

応答例

```json
[0.0,0.5,1.0,0.5,0.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `skfuzzy_triangle::membership` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port skfuzzy-triangle` を付けると単体で検証できます。

[scikit-fuzzy 0.5.0](https://pypi.org/project/scikit-fuzzy/0.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
