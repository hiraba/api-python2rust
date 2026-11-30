# einops-patches

[English](#english) · [日本語](#日本語)

## English

Extract flattened rectangular image patches. The reference is `einops.rearrange`. Implements '(h p) (w q) -> (h w) (p q)' for rectangular JSON matrices with positive, evenly dividing patch sizes.

From the workspace root

```sh
cargo run --locked -p einops-patches
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"matrix":[[1,2,3,4],[5,6,7,8]],"height":2,"width":2}' \
  http://127.0.0.1:8068/patches
```

Example response

```json
[[1,2,5,6],[3,4,7,8]]
```

Use `BIND_ADDR` to set the listen address or call `einops_patches::patches` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port einops-patches` to check this endpoint against Python.

[einops 0.8.2](https://pypi.org/project/einops/0.8.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

画像を矩形パッチに分割して平坦化。Python原版の `einops.rearrange` に対応します。矩形のJSON行列を対象に '(h p) (w q) -> (h w) (p q)' を実装します。パッチ寸法は各軸を割り切る正の整数です。

ワークスペースのルートで起動

```sh
cargo run --locked -p einops-patches
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"matrix":[[1,2,3,4],[5,6,7,8]],"height":2,"width":2}' \
  http://127.0.0.1:8068/patches
```

応答例

```json
[[1,2,5,6],[3,4,7,8]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `einops_patches::patches` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port einops-patches` を付けると単体で検証できます。

[einops 0.8.2](https://pypi.org/project/einops/0.8.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
