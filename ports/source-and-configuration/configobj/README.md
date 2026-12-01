# configobj-template-values

[English](#english) · [日本語](#日本語)

## English

Resolve configuration templates. The reference is `configobj.ConfigObj (template interpolation)`. Resolves $name, ${name} and $$ inside one section of string values, detecting cycles and missing keys.

From the workspace root

```sh
cargo run --locked -p configobj-template-values
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":{"base":"/srv","dir":"${base}/tea","message":"$dir $$"},"key":"message"}' \
  http://127.0.0.1:8361/template-values
```

Example response

```json
"/srv/tea $"
```

Use `BIND_ADDR` to set the listen address or call `configobj_template_values::template_values` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port configobj-template-values` to check this endpoint against Python.

[configobj 5.0.9](https://pypi.org/project/configobj/5.0.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

設定値の変数参照を展開。Python原版の `configobj.ConfigObj (template interpolation)` に対応します。1セクション内の文字列で変数参照とドル記号のエスケープを扱い、循環と未定義キーを検出します。

ワークスペースのルートで起動

```sh
cargo run --locked -p configobj-template-values
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":{"base":"/srv","dir":"${base}/tea","message":"$dir $$"},"key":"message"}' \
  http://127.0.0.1:8361/template-values
```

応答例

```json
"/srv/tea $"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `configobj_template_values::template_values` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port configobj-template-values` を付けると単体で検証できます。

[configobj 5.0.9](https://pypi.org/project/configobj/5.0.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
