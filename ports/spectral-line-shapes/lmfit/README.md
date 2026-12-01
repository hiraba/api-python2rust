# lmfit-gaussian

[English](#english) · [日本語](#日本語)

## English

Evaluate an area-normalized Gaussian line shape. The reference is `lmfit.lineshapes.gaussian`. Computes samples for a center, positive sigma and signed integrated amplitude. Includes lmfit’s small-denominator floor.

From the workspace root

```sh
cargo run --locked -p lmfit-gaussian
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":[-1,0,1],"center":0,"sigma":1,"amplitude":1}' \
  http://127.0.0.1:8230/gaussian
```

Example response

```json
[0.24197072451914337,0.3989422804014327,0.24197072451914337]
```

Use `BIND_ADDR` to set the listen address or call `lmfit_gaussian::gaussian` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port lmfit-gaussian` to check this endpoint against Python.

[lmfit 1.3.4](https://pypi.org/project/lmfit/1.3.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

面積で正規化したガウス型の線形状を計算。Python原版の `lmfit.lineshapes.gaussian` に対応します。中心・正の標準偏差・符号付き積分強度から評価点ごとの値を計算し、原版の微小分母の下限を適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p lmfit-gaussian
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":[-1,0,1],"center":0,"sigma":1,"amplitude":1}' \
  http://127.0.0.1:8230/gaussian
```

応答例

```json
[0.24197072451914337,0.3989422804014327,0.24197072451914337]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `lmfit_gaussian::gaussian` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port lmfit-gaussian` を付けると単体で検証できます。

[lmfit 1.3.4](https://pypi.org/project/lmfit/1.3.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
