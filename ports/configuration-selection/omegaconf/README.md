# omegaconf-select

[English](#english) · [日本語](#日本語)

## English

Resolve dotted paths in configuration trees. The reference is `omegaconf.OmegaConf.select`. Selects plain JSON configuration values using dotted alphanumeric keys and signed list indices. Returns the supplied default for missing entries. Interpolation and structured configs are outside this API.

From the workspace root

```sh
cargo run --locked -p omegaconf-select
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"config":{"train":{"sizes":[32,64]}},"path":"train.sizes.1","default":null}' \
  http://127.0.0.1:8181/select-value
```

Example response

```json
64
```

Use `BIND_ADDR` to set the listen address or call `omegaconf_select::select_value` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port omegaconf-select` to check this endpoint against Python.

[omegaconf 2.4.0](https://pypi.org/project/omegaconf/2.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

設定ツリーをドット区切りパスで参照。Python原版の `omegaconf.OmegaConf.select` に対応します。通常のJSON設定から英数字のキーと符号付きの配列インデックスで値を取り出し、未定義なら既定値を返します。変数補間・構造化設定は対象外です。

ワークスペースのルートで起動

```sh
cargo run --locked -p omegaconf-select
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"config":{"train":{"sizes":[32,64]}},"path":"train.sizes.1","default":null}' \
  http://127.0.0.1:8181/select-value
```

応答例

```json
64
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `omegaconf_select::select_value` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port omegaconf-select` を付けると単体で検証できます。

[omegaconf 2.4.0](https://pypi.org/project/omegaconf/2.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
