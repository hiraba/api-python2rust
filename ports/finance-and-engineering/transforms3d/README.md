# transforms3d-euler-quaternion

[English](#english) · [日本語](#日本語)

## English

Convert static XYZ Euler angles to a quaternion. The reference is `transforms3d.euler.euler2quat`. Takes three angles in radians and returns quaternion components in w, x, y, z order.

From the workspace root

```sh
cargo run --locked -p transforms3d-euler-quaternion
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"angles":[0.2,-0.5,0.7]}' \
  http://127.0.0.1:8408/euler-quaternion
```

Example response

```json
[0.8971535362136324,0.17527582702373243,-0.19807502457054757,0.3537798772710203]
```

Use `BIND_ADDR` to set the listen address or call `transforms3d_euler_quaternion::euler_quaternion` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port transforms3d-euler-quaternion` to check this endpoint against Python.

[transforms3d 0.4.2](https://pypi.org/project/transforms3d/0.4.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

XYZ固定軸オイラー角をクォータニオンに変換。Python原版の `transforms3d.euler.euler2quat` に対応します。3角をラジアンで受け、w・x・y・zの順で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p transforms3d-euler-quaternion
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"angles":[0.2,-0.5,0.7]}' \
  http://127.0.0.1:8408/euler-quaternion
```

応答例

```json
[0.8971535362136324,0.17527582702373243,-0.19807502457054757,0.3537798772710203]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `transforms3d_euler_quaternion::euler_quaternion` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port transforms3d-euler-quaternion` を付けると単体で検証できます。

[transforms3d 0.4.2](https://pypi.org/project/transforms3d/0.4.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
