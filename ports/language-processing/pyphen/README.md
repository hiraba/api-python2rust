# pyphen-pattern-hyphens

[English](#english) · [日本語](#日本語)

## English

Find hyphenation positions using supplied patterns. The reference is `pyphen.Pyphen.positions`. Supports standard digit-weighted, lowercase ASCII Liang patterns and configurable left/right margins. No dictionary download is needed.

From the workspace root

```sh
cargo run --locked -p pyphen-pattern-hyphens
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"word":"banana","patterns":["ba1na","na1na"],"left":1,"right":1}' \
  http://127.0.0.1:8402/pattern-hyphens
```

Example response

```json
[2,4]
```

Use `BIND_ADDR` to set the listen address or call `pyphen_pattern_hyphens::pattern_hyphens` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port pyphen-pattern-hyphens` to check this endpoint against Python.

[pyphen 0.19.0](https://pypi.org/project/pyphen/0.19.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

パターンからハイフネーション位置を求める。Python原版の `pyphen.Pyphen.positions` に対応します。ASCII小文字のLiangパターンと左右余白を入力し、辞書のダウンロードなしで位置を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pyphen-pattern-hyphens
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"word":"banana","patterns":["ba1na","na1na"],"left":1,"right":1}' \
  http://127.0.0.1:8402/pattern-hyphens
```

応答例

```json
[2,4]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pyphen_pattern_hyphens::pattern_hyphens` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port pyphen-pattern-hyphens` を付けると単体で検証できます。

[pyphen 0.19.0](https://pypi.org/project/pyphen/0.19.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
