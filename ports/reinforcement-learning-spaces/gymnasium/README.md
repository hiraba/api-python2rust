# gymnasium-multidiscrete

[English](#english) · [日本語](#日本語)

## English

Encode MultiDiscrete actions as one-hot vectors. The reference is `gymnasium.spaces.utils.flatten`. Supports one-dimensional positive category counts, optional signed starts and one action per component. Output is limited to 65536 entries.

From the workspace root

```sh
cargo run --locked -p gymnasium-multidiscrete
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"sizes":[3,2],"action":[2,0]}' \
  http://127.0.0.1:8170/flatten-action
```

Example response

```json
[0,0,1,1,0]
```

Use `BIND_ADDR` to set the listen address or call `gymnasium_multidiscrete::flatten_action` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port gymnasium-multidiscrete` to check this endpoint against Python.

[gymnasium 1.4.0](https://pypi.org/project/gymnasium/1.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

MultiDiscreteの行動をone-hotベクトルに変換。Python原版の `gymnasium.spaces.utils.flatten` に対応します。1次元のカテゴリ数、任意の開始値、各成分の行動から長さ65536までのベクトルを生成します。

ワークスペースのルートで起動

```sh
cargo run --locked -p gymnasium-multidiscrete
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"sizes":[3,2],"action":[2,0]}' \
  http://127.0.0.1:8170/flatten-action
```

応答例

```json
[0,0,1,1,0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `gymnasium_multidiscrete::flatten_action` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port gymnasium-multidiscrete` を付けると単体で検証できます。

[gymnasium 1.4.0](https://pypi.org/project/gymnasium/1.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
