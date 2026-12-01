# piexif-user-comment

[English](#english) · [日本語](#日本語)

## English

Encode an EXIF UserComment payload. The reference is `piexif.helper.UserComment.dump`. Supports ASCII and big-endian UTF-16 with the corresponding eight-byte EXIF prefix.

From the workspace root

```sh
cargo run --locked -p piexif-user-comment
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"雪😀","encoding":"unicode"}' \
  http://127.0.0.1:8263/user-comment
```

Example response

```json
[85,78,73,67,79,68,69,0,150,234,216,61,222,0]
```

Use `BIND_ADDR` to set the listen address or call `piexif_user_comment::user_comment` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port piexif-user-comment` to check this endpoint against Python.

[piexif 1.1.3](https://pypi.org/project/piexif/1.1.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

EXIFのUserCommentを符号化。Python原版の `piexif.helper.UserComment.dump` に対応します。ASCIIまたはUTF-16BEで符号化し、EXIFの8バイトの識別子を付けます。

ワークスペースのルートで起動

```sh
cargo run --locked -p piexif-user-comment
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"雪😀","encoding":"unicode"}' \
  http://127.0.0.1:8263/user-comment
```

応答例

```json
[85,78,73,67,79,68,69,0,150,234,216,61,222,0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `piexif_user_comment::user_comment` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port piexif-user-comment` を付けると単体で検証できます。

[piexif 1.1.3](https://pypi.org/project/piexif/1.1.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
