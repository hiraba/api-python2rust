# virtualenv-interpreter-spec

[English](#english) · [日本語](#日本語)

## English

Parse Python interpreter selectors. The reference is `virtualenv.discovery.py_spec.PythonSpec.from_string_spec`. Handles python, cpython and pypy prefixes with dotted versions, optional t and 32/64-bit suffixes.

From the workspace root

```sh
cargo run --locked -p virtualenv-interpreter-spec
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"spec":"cpython3.12.2-64"}' \
  http://127.0.0.1:8234/interpreter-spec
```

Example response

```json
{"implementation":"cpython","major":3,"minor":12,"micro":2,"free_threaded":false,"architecture":64}
```

Use `BIND_ADDR` to set the listen address or call `virtualenv_interpreter_spec::interpreter_spec` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port virtualenv-interpreter-spec` to check this endpoint against Python.

[virtualenv 20.30.0](https://pypi.org/project/virtualenv/20.30.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Pythonインタープリタの指定を解析。Python原版の `virtualenv.discovery.py_spec.PythonSpec.from_string_spec` に対応します。python・cpython・pypy、ドット区切りの版、tと32/64ビットの指定に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p virtualenv-interpreter-spec
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"spec":"cpython3.12.2-64"}' \
  http://127.0.0.1:8234/interpreter-spec
```

応答例

```json
{"implementation":"cpython","major":3,"minor":12,"micro":2,"free_threaded":false,"architecture":64}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `virtualenv_interpreter_spec::interpreter_spec` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port virtualenv-interpreter-spec` を付けると単体で検証できます。

[virtualenv 20.30.0](https://pypi.org/project/virtualenv/20.30.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
