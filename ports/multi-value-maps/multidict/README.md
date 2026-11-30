# multidict-values

[English](#english) · [日本語](#日本語)

## English

Look up every value for a repeated key. The reference is `multidict.MultiDict.getall`. Case-sensitive UTF-8 string pairs retain insertion order. Missing keys use an empty list as the supplied default.

From the workspace root

```sh
cargo run --locked -p multidict-values
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pairs":[["tag","red"],["Tag","x"],["tag","blue"]],"key":"tag"}' \
  http://127.0.0.1:8060/getall
```

Example response

```json
["red","blue"]
```

Use `BIND_ADDR` to set the listen address or call `multidict_values::getall` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port multidict-values` to check this endpoint against Python.

[multidict 7.2.1](https://pypi.org/project/multidict/7.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

重複キーに対応する値の一括取得。Python原版の `multidict.MultiDict.getall` に対応します。大文字と小文字を区別し、文字列のペアの挿入順を保持します。キーがない場合は空配列を既定値として返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p multidict-values
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pairs":[["tag","red"],["Tag","x"],["tag","blue"]],"key":"tag"}' \
  http://127.0.0.1:8060/getall
```

応答例

```json
["red","blue"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `multidict_values::getall` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port multidict-values` を付けると単体で検証できます。

[multidict 7.2.1](https://pypi.org/project/multidict/7.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
