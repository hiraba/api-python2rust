# natsort-integers

[English](#english) · [日本語](#日本語)

## English

Sort filenames by embedded integer values. The reference is `natsort.natsorted`. Uses stable case-sensitive sorting of ASCII strings and unsigned digit runs of at most 128 digits. Leading zeroes compare equally.

From the workspace root

```sh
cargo run --locked -p natsort-integers
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":["file10","file2","file01","file1"]}' \
  http://127.0.0.1:8165/natural-sort
```

Example response

```json
["file01","file1","file2","file10"]
```

Use `BIND_ADDR` to set the listen address or call `natsort_integers::natural_sort` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port natsort-integers` to check this endpoint against Python.

[natsort 8.4.0](https://pypi.org/project/natsort/8.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ファイル名を埋め込み整数の値で自然順に整列。Python原版の `natsort.natsorted` に対応します。ASCII文字列を大文字小文字を区別して安定ソートします。連続128桁までの数字を整数として扱い、先頭のゼロは同値とします。

ワークスペースのルートで起動

```sh
cargo run --locked -p natsort-integers
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":["file10","file2","file01","file1"]}' \
  http://127.0.0.1:8165/natural-sort
```

応答例

```json
["file01","file1","file2","file10"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `natsort_integers::natural_sort` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port natsort-integers` を付けると単体で検証できます。

[natsort 8.4.0](https://pypi.org/project/natsort/8.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
