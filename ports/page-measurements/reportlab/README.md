# reportlab-length

[English](#english) · [日本語](#日本語)

## English

Convert page measurements into typographic points. The reference is `reportlab.lib.units.toLength`. Accepts finite decimal numbers with cm, in, pt, i, mm or pica suffixes; a bare number already denotes points.

From the workspace root

```sh
cargo run --locked -p reportlab-length
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"length":"25.4mm"}' \
  http://127.0.0.1:8134/to-points
```

Example response

```json
72.0
```

Use `BIND_ADDR` to set the listen address or call `reportlab_length::to_points` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port reportlab-length` to check this endpoint against Python.

[reportlab 5.1.2](https://pypi.org/project/reportlab/5.1.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ページ寸法を組版用のポイントに換算。Python原版の `reportlab.lib.units.toLength` に対応します。有限の十進数とcm・in・pt・i・mm・picaの接尾辞に対応します。単位省略時はポイントとして扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p reportlab-length
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"length":"25.4mm"}' \
  http://127.0.0.1:8134/to-points
```

応答例

```json
72.0
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `reportlab_length::to_points` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port reportlab-length` を付けると単体で検証できます。

[reportlab 5.1.2](https://pypi.org/project/reportlab/5.1.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
