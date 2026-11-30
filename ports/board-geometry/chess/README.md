# chess-attacks

[English](#english) · [日本語](#日本語)

## English

Find attacked squares from a chess position. The reference is `chess.Board.attacks`. Takes the piece-placement field of standard FEN and a source square, with no promoted-piece markers. Includes defended occupied squares and geometric attacks by pinned pieces. Results follow a1-to-h8 square order.

From the workspace root

```sh
cargo run --locked -p chess-attacks
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"placement":"8/8/8/8/8/8/8/1N6","square":"b1"}' \
  http://127.0.0.1:8112/attacks
```

Example response

```json
["d2","a3","c3"]
```

Use `BIND_ADDR` to set the listen address or call `chess_attacks::attacks` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port chess-attacks` to check this endpoint against Python.

[chess 1.11.2](https://pypi.org/project/chess/1.11.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

チェスの局面から駒の利きマスを列挙。Python原版の `chess.Board.attacks` に対応します。標準FENの駒配置フィールドと開始マスを指定します。昇格マーカーは対象外です。味方の駒で占有されたマスやピンされた駒の利きも含め、a1～h8のマス順で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p chess-attacks
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"placement":"8/8/8/8/8/8/8/1N6","square":"b1"}' \
  http://127.0.0.1:8112/attacks
```

応答例

```json
["d2","a3","c3"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `chess_attacks::attacks` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port chess-attacks` を付けると単体で検証できます。

[chess 1.11.2](https://pypi.org/project/chess/1.11.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
