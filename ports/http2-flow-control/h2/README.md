# h2-window-updates

[English](#english) · [日本語](#日本語)

## English

Calculate HTTP/2 receive-window updates. The reference is `h2.windows.WindowManager`. Consumes and then processes each chunk in sequence. Returns the suggested increment and remaining window after each chunk. The initial window ranges from 1 to 2147483647.

From the workspace root

```sh
cargo run --locked -p h2-window-updates
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"initial":10,"chunks":[2,2,2,4]}' \
  http://127.0.0.1:8209/window-updates
```

Example response

```json
[[0,8],[0,6],[6,10],[0,6]]
```

Use `BIND_ADDR` to set the listen address or call `h2_window_updates::window_updates` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port h2-window-updates` to check this endpoint against Python.

[h2 4.4.1](https://pypi.org/project/h2/4.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTTP/2の受信ウィンドウ更新量を計算。Python原版の `h2.windows.WindowManager` に対応します。各チャンクを順に受信・処理し、推奨増分と残りのウィンドウを返します。初期サイズは1〜2147483647です。

ワークスペースのルートで起動

```sh
cargo run --locked -p h2-window-updates
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"initial":10,"chunks":[2,2,2,4]}' \
  http://127.0.0.1:8209/window-updates
```

応答例

```json
[[0,8],[0,6],[6,10],[0,6]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `h2_window_updates::window_updates` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port h2-window-updates` を付けると単体で検証できます。

[h2 4.4.1](https://pypi.org/project/h2/4.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
