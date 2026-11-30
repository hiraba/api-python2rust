# pyrsistent-vector

[English](#english) · [日本語](#日本語)

## English

Apply indexed updates to a persistent vector. The reference is `pyrsistent.PVector.set`. Updates run in order on a copy. Negative indices count from the end and an index equal to the current length appends a value.

From the workspace root

```sh
cargo run --locked -p pyrsistent-vector
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,2],"updates":[[-1,3],[2,4]]}' \
  http://127.0.0.1:8080/set-many
```

Example response

```json
[1,3,4]
```

Use `BIND_ADDR` to set the listen address or call `pyrsistent_vector::set_many` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port pyrsistent-vector` to check this endpoint against Python.

[pyrsistent 0.20.0](https://pypi.org/project/pyrsistent/0.20.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

永続ベクトルへ添字で更新を適用。Python原版の `pyrsistent.PVector.set` に対応します。コピーに対して順番に更新します。負の添字は末尾基準で、現在の長さと同じ添字は値を追記します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pyrsistent-vector
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,2],"updates":[[-1,3],[2,4]]}' \
  http://127.0.0.1:8080/set-many
```

応答例

```json
[1,3,4]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pyrsistent_vector::set_many` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port pyrsistent-vector` を付けると単体で検証できます。

[pyrsistent 0.20.0](https://pypi.org/project/pyrsistent/0.20.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
