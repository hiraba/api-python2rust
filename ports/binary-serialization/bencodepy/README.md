# bencodepy-encode

[English](#english) · [日本語](#日本語)

## English

Encode sorted bencode dictionaries. The reference is `bencodepy.encode`. Encodes UTF-8 strings, integers, lists and dictionaries with lexicographically sorted UTF-8 keys.

From the workspace root

```sh
cargo run --locked -p bencodepy-encode
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":{"name":"猫","sizes":[12,-3]}}' \
  http://127.0.0.1:8258/encode
```

Example response

```json
[100,52,58,110,97,109,101,51,58,231,140,171,53,58,115,105,122,101,115,108,105,49,50,101,105,45,51,101,101,101]
```

Use `BIND_ADDR` to set the listen address or call `bencodepy_encode::encode` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port bencodepy-encode` to check this endpoint against Python.

[bencodepy 0.9.5](https://pypi.org/project/bencodepy/0.9.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

キー順にbencodeを符号化。Python原版の `bencodepy.encode` に対応します。文字列、整数、リストと辞書を扱い、辞書キーはUTF-8のバイト順に並べます。

ワークスペースのルートで起動

```sh
cargo run --locked -p bencodepy-encode
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":{"name":"猫","sizes":[12,-3]}}' \
  http://127.0.0.1:8258/encode
```

応答例

```json
[100,52,58,110,97,109,101,51,58,231,140,171,53,58,115,105,122,101,115,108,105,49,50,101,105,45,51,101,101,101]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `bencodepy_encode::encode` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port bencodepy-encode` を付けると単体で検証できます。

[bencodepy 0.9.5](https://pypi.org/project/bencodepy/0.9.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
