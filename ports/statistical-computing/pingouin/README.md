# pingouin-cohen-d

[English](#english) · [日本語](#日本語)

## English

Compute independent-sample Cohen's d. The reference is `pingouin.compute_effsize`. Uses pooled sample variance with at least two observations per group and positive pooled deviation.

From the workspace root

```sh
cargo run --locked -p pingouin-cohen-d
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":[2,3,4],"y":[3,6,8,9]}' \
  http://127.0.0.1:8336/cohen-d
```

Example response

```json
-1.631883414420549
```

Use `BIND_ADDR` to set the listen address or call `pingouin_cohen_d::cohen_d` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port pingouin-cohen-d` to check this endpoint against Python.

[pingouin 0.7.0](https://pypi.org/project/pingouin/0.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

独立2群のCohenのdを計算。Python原版の `pingouin.compute_effsize` に対応します。各群2件以上の観測値と正のプール標準偏差を用いて標準化平均差を求めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p pingouin-cohen-d
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"x":[2,3,4],"y":[3,6,8,9]}' \
  http://127.0.0.1:8336/cohen-d
```

応答例

```json
-1.631883414420549
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pingouin_cohen_d::cohen_d` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port pingouin-cohen-d` を付けると単体で検証できます。

[pingouin 0.7.0](https://pypi.org/project/pingouin/0.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
