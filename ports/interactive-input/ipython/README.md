# ipython-split-input

[English](#english) · [日本語](#日本語)

## English

Split an interactive input line into command parts. The reference is `IPython.core.splitinput.split_user_input`. Accepts one line of Unicode input and preserves spacing in the remainder. Splitting does not execute the command.

From the workspace root

```sh
cargo run --locked -p ipython-split-input
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"line":"  ?%timeit data.sum()"}' \
  http://127.0.0.1:8114/split-input
```

Example response

```json
["  ","?","%timeit"," data.sum()"]
```

Use `BIND_ADDR` to set the listen address or call `ipython_split_input::split_input` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port ipython-split-input` to check this endpoint against Python.

[ipython 9.19.1](https://pypi.org/project/ipython/9.19.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

対話入力を空白・エスケープ・コマンド・引数に分解。Python原版の `IPython.core.splitinput.split_user_input` に対応します。改行のないUnicode入力を受け取り、引数部分の空白を保持します。分割したコマンドは実行しません。

ワークスペースのルートで起動

```sh
cargo run --locked -p ipython-split-input
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"line":"  ?%timeit data.sum()"}' \
  http://127.0.0.1:8114/split-input
```

応答例

```json
["  ","?","%timeit"," data.sum()"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `ipython_split_input::split_input` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port ipython-split-input` を付けると単体で検証できます。

[ipython 9.19.1](https://pypi.org/project/ipython/9.19.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
