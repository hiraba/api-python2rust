# iniconfig-sections

[English](#english) · [日本語](#日本語)

## English

Read sectioned INI configuration. The reference is `iniconfig.IniConfig`. Supports section headers, whole-line comments and single-line key/value assignments with = or :. Preserves key case.

From the workspace root

```sh
cargo run --locked -p iniconfig-sections
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"[build]\nJobs=4\n[metadata]\nname: demo"}' \
  http://127.0.0.1:8239/sections
```

Example response

```json
{"build":{"Jobs":"4"},"metadata":{"name":"demo"}}
```

Use `BIND_ADDR` to set the listen address or call `iniconfig_sections::sections` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port iniconfig-sections` to check this endpoint against Python.

[iniconfig 2.3.1](https://pypi.org/project/iniconfig/2.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

セクション付きINI設定を読み取る。Python原版の `iniconfig.IniConfig` に対応します。セクション・行単位のコメント・=または:で区切った1行の設定値に対応し、キーの大小文字を保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p iniconfig-sections
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"[build]\nJobs=4\n[metadata]\nname: demo"}' \
  http://127.0.0.1:8239/sections
```

応答例

```json
{"build":{"Jobs":"4"},"metadata":{"name":"demo"}}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `iniconfig_sections::sections` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port iniconfig-sections` を付けると単体で検証できます。

[iniconfig 2.3.1](https://pypi.org/project/iniconfig/2.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
