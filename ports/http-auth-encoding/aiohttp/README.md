# aiohttp-basic-auth

[English](#english) · [日本語](#日本語)

## English

Encode an HTTP Basic credentials header. The reference is `aiohttp.encode_basic_auth`. Defaults to UTF-8 and an empty password. Set encoding to latin1 for Latin-1. Colons are accepted in the password only. Supply sample credentials when trying the adapter.

From the workspace root

```sh
cargo run --locked -p aiohttp-basic-auth
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"login":"demo","password":"example","encoding":"latin1"}' \
  http://127.0.0.1:8059/encode
```

Example response

```json
"Basic ZGVtbzpleGFtcGxl"
```

Use `BIND_ADDR` to set the listen address or call `aiohttp_basic_auth::encode` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port aiohttp-basic-auth` to check this endpoint against Python.

[aiohttp 3.14.5](https://pypi.org/project/aiohttp/3.14.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTTP Basic認証ヘッダーの組み立て。Python原版の `aiohttp.encode_basic_auth` に対応します。既定はUTF-8と空のパスワードです。encodingにlatin1を指定するとLatin-1になり、コロンはパスワード内で使えます。HTTPの試用にはサンプルの認証情報を使います。

ワークスペースのルートで起動

```sh
cargo run --locked -p aiohttp-basic-auth
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"login":"demo","password":"example","encoding":"latin1"}' \
  http://127.0.0.1:8059/encode
```

応答例

```json
"Basic ZGVtbzpleGFtcGxl"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `aiohttp_basic_auth::encode` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port aiohttp-basic-auth` を付けると単体で検証できます。

[aiohttp 3.14.5](https://pypi.org/project/aiohttp/3.14.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
