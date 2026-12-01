# pygtrie-longest-prefix

[English](#english) · [日本語](#日本語)

## English

Find the longest matching character prefix. The reference is `pygtrie.CharTrie.longest_prefix`. Returns the longest stored nonempty string key and its value, or null when there is no match.

From the workspace root

```sh
cargo run --locked -p pygtrie-longest-prefix
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"entries":{"tea":"drink","teapot":"object"},"text":"teapots"}' \
  http://127.0.0.1:8396/longest-prefix
```

Example response

```json
["teapot","object"]
```

Use `BIND_ADDR` to set the listen address or call `pygtrie_longest_prefix::longest_prefix` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port pygtrie-longest-prefix` to check this endpoint against Python.

[pygtrie 2.6.2](https://pypi.org/project/pygtrie/2.6.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

最長一致する接頭辞を検索。Python原版の `pygtrie.CharTrie.longest_prefix` に対応します。入力の先頭に一致する最長の非空キーと値を返し、一致がなければnullにします。

ワークスペースのルートで起動

```sh
cargo run --locked -p pygtrie-longest-prefix
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"entries":{"tea":"drink","teapot":"object"},"text":"teapots"}' \
  http://127.0.0.1:8396/longest-prefix
```

応答例

```json
["teapot","object"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pygtrie_longest_prefix::longest_prefix` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port pygtrie-longest-prefix` を付けると単体で検証できます。

[pygtrie 2.6.2](https://pypi.org/project/pygtrie/2.6.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
