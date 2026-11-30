# seaborn-desaturate

[English](#english) · [日本語](#日本語)

## English

Desaturate RGB colors at constant HSL lightness. The reference is `seaborn.desaturate`. Accepts normalized RGB triples and a saturation multiplier from 0 to 1.

From the workspace root

```sh
cargo run --locked -p seaborn-desaturate
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rgb":[0.8,0.2,0.4],"proportion":0.5}' \
  http://127.0.0.1:8069/desaturate
```

Example response

```json
[0.65,0.35,0.45]
```

Use `BIND_ADDR` to set the listen address or call `seaborn_desaturate::desaturate` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port seaborn-desaturate` to check this endpoint against Python.

[seaborn 0.13.2](https://pypi.org/project/seaborn/0.13.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HSL明度を保つRGB彩度調整。Python原版の `seaborn.desaturate` に対応します。0～1のRGB値3個と、0～1の彩度倍率を受け付けます。

ワークスペースのルートで起動

```sh
cargo run --locked -p seaborn-desaturate
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rgb":[0.8,0.2,0.4],"proportion":0.5}' \
  http://127.0.0.1:8069/desaturate
```

応答例

```json
[0.65,0.35,0.45]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `seaborn_desaturate::desaturate` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port seaborn-desaturate` を付けると単体で検証できます。

[seaborn 0.13.2](https://pypi.org/project/seaborn/0.13.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
