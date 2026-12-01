# blinker-subscribers

[English](#english) · [日本語](#日本語)

## English

Select subscribers for a named sender. The reference is `blinker.Signal.receivers_for`. Each subscription supplies a receiver name and a sender name or null for ANY. Returns unique matching receiver names in sorted order.

From the workspace root

```sh
cargo run --locked -p blinker-subscribers
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"subscriptions":[["log",null],["save","editor"],["save",null],["backup","clock"]],"sender":"editor"}' \
  http://127.0.0.1:8249/subscribers
```

Example response

```json
["log","save"]
```

Use `BIND_ADDR` to set the listen address or call `blinker_subscribers::subscribers` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port blinker-subscribers` to check this endpoint against Python.

[blinker 1.9.0](https://pypi.org/project/blinker/1.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

送信元に対応するシグナル購読者を抽出。Python原版の `blinker.Signal.receivers_for` に対応します。購読者名と送信元名を指定し、nullは全送信元を表します。一致する購読者を重複なしの名前順で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p blinker-subscribers
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"subscriptions":[["log",null],["save","editor"],["save",null],["backup","clock"]],"sender":"editor"}' \
  http://127.0.0.1:8249/subscribers
```

応答例

```json
["log","save"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `blinker_subscribers::subscribers` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port blinker-subscribers` を付けると単体で検証できます。

[blinker 1.9.0](https://pypi.org/project/blinker/1.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
