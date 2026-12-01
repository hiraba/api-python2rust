# setuptools-packages

[English](#english) · [日本語](#日本語)

## English

Discover regular Python packages from a file listing. The reference is `setuptools.find_packages`. Accepts relative POSIX file paths and returns sorted regular package names using the default exclusions. Each ancestor must contain __init__.py.

From the workspace root

```sh
cargo run --locked -p setuptools-packages
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"files":["kit/__init__.py","kit/io/__init__.py","src/other/__init__.py"]}' \
  http://127.0.0.1:8146/find-packages
```

Example response

```json
["kit","kit.io"]
```

Use `BIND_ADDR` to set the listen address or call `setuptools_packages::find_packages` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port setuptools-packages` to check this endpoint against Python.

[setuptools 84.2.1](https://pypi.org/project/setuptools/84.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ファイル一覧からPythonパッケージを検出。Python原版の `setuptools.find_packages` に対応します。相対POSIXパスから、各親階層に__init__.pyがある通常パッケージを標準除外規則に従って検出し、名前順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p setuptools-packages
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"files":["kit/__init__.py","kit/io/__init__.py","src/other/__init__.py"]}' \
  http://127.0.0.1:8146/find-packages
```

応答例

```json
["kit","kit.io"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `setuptools_packages::find_packages` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port setuptools-packages` を付けると単体で検証できます。

[setuptools 84.2.1](https://pypi.org/project/setuptools/84.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
