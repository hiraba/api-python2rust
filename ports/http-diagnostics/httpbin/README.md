# httpbin-inspect

HTTP クライアントの接続元や User-Agent を手元で確認するための httpbin 部分移植です。

```sh
cargo run --locked -p httpbin-inspect
```

| GET パス | 応答 |
| --- | --- |
| `/ip` | `{"origin":"127.0.0.1"}`。X-Forwarded-For があれば受信値を表示 |
| `/user-agent` | クライアントが送った User-Agent を `user-agent` キーで返す |
| `/uuid` | リクエストごとに生成した UUID v4 を `uuid` キーで返す |
| `/robots.txt` | `/deny` を Disallow に指定したテキスト |

```sh
curl -A 'my-client/1.0' http://127.0.0.1:8001/user-agent
```

User-Agent が欠落・不正の場合は 400 を返します。X-Forwarded-For はクライアントが指定できる診断用の値です。原版の CORS 設定や、表の外のエンドポイントは移植対象外です。

Python 原版は httpbin 0.10.4 です。MIT と ISC から選択できます。[対象コード](https://github.com/psf/httpbin/blob/f7b02ae1c6f760a26d08e0e080097e6c9b2cc923/httpbin/core.py) · [ライセンス条件](LICENSE) · [MIT](LICENSE.MIT) · [ISC](LICENSE.ISC)
