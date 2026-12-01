# voluptuous-clamp

[English](#english) · [日本語](#日本語)

## English

Clamp numerical settings to optional bounds. The reference is `voluptuous.Clamp`. Applies Clamp to finite scalar values using optional inclusive minimum and maximum bounds.

From the workspace root

```sh
cargo run --locked -p voluptuous-clamp
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[-2,2,9],"minimum":0,"maximum":5}' \
  http://127.0.0.1:8242/clamp
```

Example response

```json
[0,2,5]
```

Use `BIND_ADDR` to set the listen address or call `voluptuous_clamp::clamp` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port voluptuous-clamp` to check this endpoint against Python.

[voluptuous 0.16.0](https://pypi.org/project/voluptuous/0.16.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

数値設定を任意の上下限に丸める。Python原版の `voluptuous.Clamp` に対応します。有限の数値列に、指定した下限・上限を含むClampを適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p voluptuous-clamp
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[-2,2,9],"minimum":0,"maximum":5}' \
  http://127.0.0.1:8242/clamp
```

応答例

```json
[0,2,5]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `voluptuous_clamp::clamp` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port voluptuous-clamp` を付けると単体で検証できます。

[voluptuous 0.16.0](https://pypi.org/project/voluptuous/0.16.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
