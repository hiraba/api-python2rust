# tqdm-interval

[English](#english) · [日本語](#日本語)

## English

Format elapsed or remaining seconds for progress displays. The reference is `tqdm.tqdm.format_interval`. Finite seconds with magnitude below 2^53 are truncated toward zero. Preserves the sign of a negative fractional duration.

From the workspace root

```sh
cargo run --locked -p tqdm-interval
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"seconds":3661.9}' \
  http://127.0.0.1:8119/format-interval
```

Example response

```json
"1:01:01"
```

Use `BIND_ADDR` to set the listen address or call `tqdm_interval::format_interval` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port tqdm-interval` to check this endpoint against Python.

[tqdm 4.70.1](https://pypi.org/project/tqdm/4.70.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

進捗表示の経過秒数・残り秒数を書式化。Python原版の `tqdm.tqdm.format_interval` に対応します。絶対値が2の53乗未満の有限な秒数をゼロ方向に切り捨てます。負の端数秒の符号も保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p tqdm-interval
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"seconds":3661.9}' \
  http://127.0.0.1:8119/format-interval
```

応答例

```json
"1:01:01"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tqdm_interval::format_interval` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port tqdm-interval` を付けると単体で検証できます。

[tqdm 4.70.1](https://pypi.org/project/tqdm/4.70.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
