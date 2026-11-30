# tenacity-wait

[English](#english) · [日本語](#日本語)

## English

Generate clamped exponential retry schedules. `tenacity.wait_exponential` is the Python reference. Supply one-based integer attempts and optional multiplier, exp_base, min and max in seconds. All parameters are finite and nonnegative with min ≤ max. Uses Tenacity’s 64-bit reference default maximum.

From the workspace root

```sh
cargo run --locked -p tenacity-wait
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"attempts":[1,2,3,4],"multiplier":0.5,"max":3}' \
  http://127.0.0.1:8052/wait-exponential
```

Example response

```json
[0.5,1.0,2.0,3.0]
```

Use `BIND_ADDR` to change the listener or call `tenacity_wait::wait_exponential` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port tenacity-wait`.

[tenacity 9.2.1](https://pypi.org/project/tenacity/9.2.1/) · [Apache-2.0](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

上限・下限付きの指数バックオフを計算。`tenacity.wait_exponential` を移植しました。1始まりの試行番号と、任意のmultiplier・exp_base・min・maxを指定します。設定値は有限かつ非負でmin ≤ max、結果の単位は秒です。上限の既定値は64ビット版原版に合わせています。

ワークスペースのルートから起動

```sh
cargo run --locked -p tenacity-wait
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"attempts":[1,2,3,4],"multiplier":0.5,"max":3}' \
  http://127.0.0.1:8052/wait-exponential
```

応答例

```json
[0.5,1.0,2.0,3.0]
```

待受先は `BIND_ADDR` で変更できます。Rustからは `tenacity_wait::wait_exponential` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port tenacity-wait` で選択できます。

[tenacity 9.2.1](https://pypi.org/project/tenacity/9.2.1/) · [Apache-2.0](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
