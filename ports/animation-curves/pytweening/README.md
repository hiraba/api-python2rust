# pytweening-easing

[English](#english) · [日本語](#日本語)

## English

Sample standard animation easing curves. The reference is `pytweening easing functions`. Supports easeInQuad, easeOutCubic, easeInOutSine and linear at normalized time samples.

From the workspace root

```sh
cargo run --locked -p pytweening-easing
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"curve":"easeInOutSine","times":[0,0.25,0.5,1]}' \
  http://127.0.0.1:8293/easing
```

Example response

```json
[-0.0,0.1464466094067262,0.49999999999999994,1.0]
```

Use `BIND_ADDR` to set the listen address or call `pytweening_easing::easing` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port pytweening-easing` to check this endpoint against Python.

[pytweening 1.2.0](https://pypi.org/project/pytweening/1.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

標準的なアニメーションのイージング曲線を評価。Python原版の `pytweening easing functions` に対応します。0から1の時刻について2次・3次・正弦のイージングと線形補間に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pytweening-easing
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"curve":"easeInOutSine","times":[0,0.25,0.5,1]}' \
  http://127.0.0.1:8293/easing
```

応答例

```json
[-0.0,0.1464466094067262,0.49999999999999994,1.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pytweening_easing::easing` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port pytweening-easing` を付けると単体で検証できます。

[pytweening 1.2.0](https://pypi.org/project/pytweening/1.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
