# arviz-credible-interval

[English](#english) · [日本語](#日本語)

## English

Find a sample's highest density interval. The reference is `arviz.hdi`. Uses the shortest contiguous interval in sorted one-dimensional samples, choosing the first minimum-width interval.

From the workspace root

```sh
cargo run --locked -p arviz-credible-interval
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[1,2,8,3,20],"probability":0.5}' \
  http://127.0.0.1:8337/credible-interval
```

Example response

```json
[1.0,3.0]
```

Use `BIND_ADDR` to set the listen address or call `arviz_credible_interval::credible_interval` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port arviz-credible-interval` to check this endpoint against Python.

[arviz 0.22.0](https://pypi.org/project/arviz/0.22.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

サンプルから最高密度区間を求める。Python原版の `arviz.hdi` に対応します。1次元データを並べ、指定確率に対応する最短区間を選びます。同幅では最初の区間を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p arviz-credible-interval
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[1,2,8,3,20],"probability":0.5}' \
  http://127.0.0.1:8337/credible-interval
```

応答例

```json
[1.0,3.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `arviz_credible_interval::credible_interval` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port arviz-credible-interval` を付けると単体で検証できます。

[arviz 0.22.0](https://pypi.org/project/arviz/0.22.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
