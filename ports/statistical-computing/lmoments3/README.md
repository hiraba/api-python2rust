# lmoments3-sample-lmoments

[English](#english) · [日本語](#日本語)

## English

Compute the first two sample L-moments. The reference is `lmoments3.lmom_ratios`. Returns L-location and L-scale from a sample of at least two finite numbers.

From the workspace root

```sh
cargo run --locked -p lmoments3-sample-lmoments
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[3,1,7,2]}' \
  http://127.0.0.1:8339/sample-lmoments
```

Example response

```json
[3.25,1.5833333333333333]
```

Use `BIND_ADDR` to set the listen address or call `lmoments3_sample_lmoments::sample_lmoments` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port lmoments3-sample-lmoments` to check this endpoint against Python.

[lmoments3 1.0.8](https://pypi.org/project/lmoments3/1.0.8/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

標本の第1・第2 Lモーメントを計算。Python原版の `lmoments3.lmom_ratios` に対応します。2件以上の数値を受け取り、L位置とL尺度を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p lmoments3-sample-lmoments
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[3,1,7,2]}' \
  http://127.0.0.1:8339/sample-lmoments
```

応答例

```json
[3.25,1.5833333333333333]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `lmoments3_sample_lmoments::sample_lmoments` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port lmoments3-sample-lmoments` を付けると単体で検証できます。

[lmoments3 1.0.8](https://pypi.org/project/lmoments3/1.0.8/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
