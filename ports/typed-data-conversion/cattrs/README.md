# cattrs-typed-pairs

[English](#english) · [日本語](#日本語)

## English

Structure pairs as typed integer tuples. The reference is `cattrs.structure`. Structures pairs of signed 64-bit integers or decimal integer strings into list[tuple[int,int]].

From the workspace root

```sh
cargo run --locked -p cattrs-typed-pairs
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pairs":[["2",3],["-8","+9"]]}' \
  http://127.0.0.1:8243/typed-pairs
```

Example response

```json
[[2,3],[-8,9]]
```

Use `BIND_ADDR` to set the listen address or call `cattrs_typed_pairs::typed_pairs` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port cattrs-typed-pairs` to check this endpoint against Python.

[cattrs 26.2.1](https://pypi.org/project/cattrs/26.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ペアを整数タプルの列に型変換。Python原版の `cattrs.structure` に対応します。64ビット整数または10進整数の文字列のペアを、整数タプルのリストに変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p cattrs-typed-pairs
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pairs":[["2",3],["-8","+9"]]}' \
  http://127.0.0.1:8243/typed-pairs
```

応答例

```json
[[2,3],[-8,9]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `cattrs_typed_pairs::typed_pairs` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port cattrs-typed-pairs` を付けると単体で検証できます。

[cattrs 26.2.1](https://pypi.org/project/cattrs/26.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
