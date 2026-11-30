# mini-text-tools

[English](#english) · [日本語](#日本語)

## English

A GET API for URL slugs, UTF-8 text digests and standard Base64 conversion.

```sh
cargo run --locked -p mini-text-tools
```

| Example | Result |
| --- | --- |
| `GET /slug?text=Hello+World` | `{"slug":"hello-world"}` |
| `GET /hash?text=abc` | Lowercase hexadecimal SHA-256 digest in the `hex` field |
| `GET /b64?text=hello` | `{"result":"aGVsbG8="}` |
| `GET /b64?text=aGVsbG8%3D&op=decode` | `{"result":"hello"}` |

URL-encode values containing non-ASCII characters or punctuation.

```sh
curl --get http://127.0.0.1:8004/b64 --data-urlencode 'text=東京 + 大阪'
```

Slugs use Unicode NFKD normalization, keep ASCII letters and digits, separate words with hyphens, and truncate the result to 80 characters. Input with no ASCII letters or digits produces `slug`. The `algo` parameter accepts md5, sha1, sha256 or sha512. Base64 decoding returns a UTF-8 string. Missing parameters, invalid encoded text, and unknown algorithms or operations return 400 with a JSON error.

Set `BIND_ADDR` to change the listening address. This port covers the three endpoints above and their JSON responses. Other upstream tools, Unix sockets and CORS headers are outside its scope. Compatibility tests call the bundled Python request handler.

Based on wminno/mini-tools. [Pinned Python source](https://github.com/wminno/mini-tools/blob/c2880774572dd8056e394795a2bf595afc9c875b/server.py) · [MIT license](LICENSE)

## 日本語

URL 用スラッグの作成、UTF-8 文字列のハッシュ計算、標準 Base64 の変換に使える GET API です。

```sh
cargo run --locked -p mini-text-tools
```

| 例 | 結果 |
| --- | --- |
| `GET /slug?text=Hello+World` | `{"slug":"hello-world"}` |
| `GET /hash?text=abc` | SHA-256 の小文字16進数を `hex` に返す |
| `GET /b64?text=hello` | `{"result":"aGVsbG8="}` |
| `GET /b64?text=aGVsbG8%3D&op=decode` | `{"result":"hello"}` |

日本語や記号を含む入力には URL エンコードを使います。

```sh
curl --get http://127.0.0.1:8004/b64 --data-urlencode 'text=東京 + 大阪'
```

スラッグは Unicode の NFKD 正規化後に ASCII の英数字とハイフンを使い、最大80文字に切り詰めます。ASCII に変換できる英数字がなければ原版と同じ `slug` になります。ハッシュの `algo` は md5、sha1、sha256、sha512 に対応します。Base64 の復号結果は UTF-8 文字列です。必須引数の欠落、不正な符号列・アルゴリズム・操作には 400 と JSON のエラーを返します。

待受先は `BIND_ADDR` で変更できます。移植範囲は表の3エンドポイントとその JSON 応答です。原版のほかのツール、Unix ソケット、CORS ヘッダーは対象外です。比較テストは同梱した原版のリクエスト処理関数を呼び出します。

移植元は wminno/mini-tools です。[固定した Python 原版](https://github.com/wminno/mini-tools/blob/c2880774572dd8056e394795a2bf595afc9c875b/server.py) · [MIT ライセンス](LICENSE)
