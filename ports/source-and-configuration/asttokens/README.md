# asttokens-source-positions

[English](#english) · [日本語](#日本語)

## English

Map character offsets to source positions. The reference is `asttokens.LineNumbers.offset_to_line`. Counts Unicode code points and recognizes CR, LF and CRLF. Out-of-range offsets are clamped.

From the workspace root

```sh
cargo run --locked -p asttokens-source-positions
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"雪\r\nabc\n","offsets":[0,1,2,3,7,20]}' \
  http://127.0.0.1:8354/source-positions
```

Example response

```json
[[1,0],[1,1],[1,2],[2,0],[3,0],[3,0]]
```

Use `BIND_ADDR` to set the listen address or call `asttokens_source_positions::source_positions` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port asttokens-source-positions` to check this endpoint against Python.

[asttokens 3.0.2](https://pypi.org/project/asttokens/3.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

文字オフセットを行・列に変換。Python原版の `asttokens.LineNumbers.offset_to_line` に対応します。Unicodeコードポイント、CR・LF・CRLFに対応し、範囲外は端に丸めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p asttokens-source-positions
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"雪\r\nabc\n","offsets":[0,1,2,3,7,20]}' \
  http://127.0.0.1:8354/source-positions
```

応答例

```json
[[1,0],[1,1],[1,2],[2,0],[3,0],[3,0]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `asttokens_source_positions::source_positions` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port asttokens-source-positions` を付けると単体で検証できます。

[asttokens 3.0.2](https://pypi.org/project/asttokens/3.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
