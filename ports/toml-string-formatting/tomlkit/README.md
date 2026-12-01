# tomlkit-basic-string

[English](#english) · [日本語](#日本語)

## English

Quote a TOML basic string. The reference is `tomlkit.string and String.as_string`. Produces a double-quoted single-line TOML literal, escaping control characters and retaining printable Unicode.

From the workspace root

```sh
cargo run --locked -p tomlkit-basic-string
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"first\nsecond"}' \
  http://127.0.0.1:8206/quote-string
```

Example response

```json
"\"first\\nsecond\""
```

Use `BIND_ADDR` to set the listen address or call `tomlkit_basic_string::quote_string` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port tomlkit-basic-string` to check this endpoint against Python.

[tomlkit 0.15.3](https://pypi.org/project/tomlkit/0.15.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

TOMLの基本文字列を引用形式に変換。Python原版の `tomlkit.string and String.as_string` に対応します。制御文字をエスケープし、表示可能なUnicode文字を保持した二重引用符付きの単一行TOMLリテラルを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p tomlkit-basic-string
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"first\nsecond"}' \
  http://127.0.0.1:8206/quote-string
```

応答例

```json
"\"first\\nsecond\""
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tomlkit_basic_string::quote_string` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port tomlkit-basic-string` を付けると単体で検証できます。

[tomlkit 0.15.3](https://pypi.org/project/tomlkit/0.15.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
