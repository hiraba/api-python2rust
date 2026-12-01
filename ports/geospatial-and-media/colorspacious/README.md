# colorspacious-lab-xyz

[English](#english) · [日本語](#日本語)

## English

Convert CIELAB to CIE XYZ. The reference is `colorspacious.cspace_convert`. Uses the D65 two-degree reference white and the XYZ100 scale.

From the workspace root

```sh
cargo run --locked -p colorspacious-lab-xyz
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lab":[50,10,-20]}' \
  http://127.0.0.1:8349/lab-xyz
```

Example response

```json
[19.418157485951212,18.418651851244416,32.59652277961376]
```

Use `BIND_ADDR` to set the listen address or call `colorspacious_lab_xyz::lab_xyz` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port colorspacious-lab-xyz` to check this endpoint against Python.

[colorspacious 1.1.2](https://pypi.org/project/colorspacious/1.1.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CIELABからCIE XYZに変換。Python原版の `colorspacious.cspace_convert` に対応します。D65・2度視野の白色点と、Yを100とするXYZスケールを使用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p colorspacious-lab-xyz
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lab":[50,10,-20]}' \
  http://127.0.0.1:8349/lab-xyz
```

応答例

```json
[19.418157485951212,18.418651851244416,32.59652277961376]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `colorspacious_lab_xyz::lab_xyz` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port colorspacious-lab-xyz` を付けると単体で検証できます。

[colorspacious 1.1.2](https://pypi.org/project/colorspacious/1.1.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
