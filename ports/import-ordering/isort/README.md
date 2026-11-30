# isort-natural

[English](#english) · [日本語](#日本語)

## English

Sort import names by natural numeric order. The reference is `isort.sorting.naturally`. Stable, case-sensitive sorting of ASCII names with numeric runs, optionally reversed. Equal numeric values keep their input order.

From the workspace root

```sh
cargo run --locked -p isort-natural
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"names":["pkg10","pkg2","pkg01","pkg1"],"reverse":false}' \
  http://127.0.0.1:8109/natural-sort
```

Example response

```json
["pkg01","pkg1","pkg2","pkg10"]
```

Use `BIND_ADDR` to set the listen address or call `isort_natural::natural_sort` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port isort-natural` to check this endpoint against Python.

[isort 9.0.2](https://pypi.org/project/isort/9.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

数字を含むimport名を自然順で整列。Python原版の `isort.sorting.naturally` に対応します。ASCIIの名前を大文字・小文字を区別して安定ソートします。数字列を数値で比較し、降順にも対応します。数値が同じ項目の入力順は保ちます。

ワークスペースのルートで起動

```sh
cargo run --locked -p isort-natural
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"names":["pkg10","pkg2","pkg01","pkg1"],"reverse":false}' \
  http://127.0.0.1:8109/natural-sort
```

応答例

```json
["pkg01","pkg1","pkg2","pkg10"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `isort_natural::natural_sort` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port isort-natural` を付けると単体で検証できます。

[isort 9.0.2](https://pypi.org/project/isort/9.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
