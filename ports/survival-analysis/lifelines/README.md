# lifelines-km

[English](#english) · [日本語](#日本語)

## English

Estimate a Kaplan–Meier survival curve. The reference is `lifelines.KaplanMeierFitter.fit`. Accepts nonnegative integer durations and event flags without delayed entry. Returns (time, survival probability) pairs, including censored times and the baseline.

From the workspace root

```sh
cargo run --locked -p lifelines-km
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"observations":[[1,true],[1,false],[2,true],[3,false]]}' \
  http://127.0.0.1:8198/survival-curve
```

Example response

```json
[[0,1.0],[1,0.7500000000000001],[2,0.37500000000000006],[3,0.37500000000000006]]
```

Use `BIND_ADDR` to set the listen address or call `lifelines_km::survival_curve` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port lifelines-km` to check this endpoint against Python.

[lifelines 0.30.3](https://pypi.org/project/lifelines/0.30.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Kaplan–Meier生存曲線を推定。Python原版の `lifelines.KaplanMeierFitter.fit` に対応します。非負整数の観測期間とイベント有無を受け取り、時間と生存確率の組を返します。打ち切り時点・開始時点を含み、遅延エントリーは扱いません。

ワークスペースのルートで起動

```sh
cargo run --locked -p lifelines-km
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"observations":[[1,true],[1,false],[2,true],[3,false]]}' \
  http://127.0.0.1:8198/survival-curve
```

応答例

```json
[[0,1.0],[1,0.7500000000000001],[2,0.37500000000000006],[3,0.37500000000000006]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `lifelines_km::survival_curve` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port lifelines-km` を付けると単体で検証できます。

[lifelines 0.30.3](https://pypi.org/project/lifelines/0.30.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
