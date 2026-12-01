# hyperlink-child-path

[English](#english) · [日本語](#日本語)

## English

Append URL path segments. The reference is `hyperlink.URL.child / to_uri`. Uses an HTTP(S) origin and escapes each supplied Unicode segment as an individual path component.

From the workspace root

```sh
cargo run --locked -p hyperlink-child-path
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"origin":"https://example.org","segments":["api","a/b","東京"]}' \
  http://127.0.0.1:8306/child-path
```

Example response

```json
"https://example.org/api/a%2Fb/%E6%9D%B1%E4%BA%AC"
```

Use `BIND_ADDR` to set the listen address or call `hyperlink_child_path::child_path` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port hyperlink-child-path` to check this endpoint against Python.

[hyperlink 21.0.0](https://pypi.org/project/hyperlink/21.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

URLに子パスを追加。Python原版の `hyperlink.URL.child / to_uri` に対応します。HTTP(S)のオリジンに対し、Unicodeの各文字列を独立したパス要素としてエスケープします。

ワークスペースのルートで起動

```sh
cargo run --locked -p hyperlink-child-path
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"origin":"https://example.org","segments":["api","a/b","東京"]}' \
  http://127.0.0.1:8306/child-path
```

応答例

```json
"https://example.org/api/a%2Fb/%E6%9D%B1%E4%BA%AC"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `hyperlink_child_path::child_path` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port hyperlink-child-path` を付けると単体で検証できます。

[hyperlink 21.0.0](https://pypi.org/project/hyperlink/21.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
