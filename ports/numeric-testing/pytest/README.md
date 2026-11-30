# pytest-approx

[English](#english) · [日本語](#日本語)

## English

Compare sequences using relative and absolute tolerances. `pytest.approx` is the Python reference. Compare two arrays of finite real numbers. The default relative tolerance is 1e−6 and absolute tolerance is 1e−12. Providing abs alone disables the relative tolerance. Length differences return false.

From the workspace root

```sh
cargo run --locked -p pytest-approx
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"expected":[1.0,2.0],"actual":[1.0000001,2.0]}' \
  http://127.0.0.1:8041/approx
```

Example response

```json
true
```

Use `BIND_ADDR` to change the listener or call `pytest_approx::approx` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port pytest-approx`.

[pytest 9.2.0](https://pypi.org/project/pytest/9.2.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

絶対・相対許容誤差で数列を比較。`pytest.approx` を移植しました。有限実数の2配列を比較します。既定の相対許容誤差は1e−6、絶対許容誤差は1e−12です。absだけを渡すと相対許容誤差を使いません。長さが違う場合はfalseです。

ワークスペースのルートから起動

```sh
cargo run --locked -p pytest-approx
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"expected":[1.0,2.0],"actual":[1.0000001,2.0]}' \
  http://127.0.0.1:8041/approx
```

応答例

```json
true
```

待受先は `BIND_ADDR` で変更できます。Rustからは `pytest_approx::approx` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port pytest-approx` で選択できます。

[pytest 9.2.0](https://pypi.org/project/pytest/9.2.0/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
