# mapproxy-capabilities

[English](#english) · [日本語](#日本語)

## English

Use `GET /service?SERVICE=WMS&VERSION=1.1.1&REQUEST=GetCapabilities`. The server reads `MAPPROXY_CONFIG` at startup, or uses the bundled harbor map example. Configure a WMS service title under `services.wms.md.title` and layers with a title and optional name. Layer lists and nested groups are supported.

The discovery response includes service metadata, named layers, configured SRS codes, image formats, and the GetMap URL derived from the HTTP Host. Unknown operations return a WMS ServiceException with HTTP 500. This subset serves discovery metadata. Map rendering, tiles, computed bounding boxes and the remaining capabilities fields belong to the upstream service.

From the repository root

```sh
cargo run --locked -p mapproxy-capabilities
```

In a second terminal

```sh
curl 'http://127.0.0.1:8013/service?SERVICE=WMS&VERSION=1.1.1&REQUEST=GetCapabilities'
```

Set `BIND_ADDR` to change the default listener at `127.0.0.1:8013`. Run the comparison against the pinned Python 3.12 reference on Linux or macOS.

```sh
sh tests/run_catalog_comparison.sh mapproxy
```

[MapProxy 8.1.1](https://github.com/mapproxy/mapproxy/tree/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/mapproxy/service) · [Apache-2.0](LICENSE)

## 日本語

パスは `GET /service?SERVICE=WMS&VERSION=1.1.1&REQUEST=GetCapabilities` です。`MAPPROXY_CONFIG` に指定したYAMLを起動時に読み込みます。省略時は港の地図のサンプルを使います。`services.wms.md.title` にサービス名を、各レイヤーにはタイトルと任意の名前を設定できます。レイヤーの一覧と入れ子のグループに対応します。

応答にはサービス情報、名前付きレイヤー、指定した座標参照系、画像形式、HTTPのHostから生成したGetMap用URLを含みます。未知の操作はHTTP 500とWMSのServiceExceptionを返します。地図の描画、タイル配信、範囲の自動計算、その他のCapabilities項目は原版の担当範囲です。

リポジトリのルートから起動

```sh
cargo run --locked -p mapproxy-capabilities
```

別のターミナルから取得

```sh
curl 'http://127.0.0.1:8013/service?SERVICE=WMS&VERSION=1.1.1&REQUEST=GetCapabilities'
```

待受先は既定で `127.0.0.1:8013` です。`BIND_ADDR` で変更できます。Linux・macOSでPython 3.12を用意すると、固定した原版との比較テストを実行できます。

```sh
sh tests/run_catalog_comparison.sh mapproxy
```

[MapProxy 8.1.1](https://github.com/mapproxy/mapproxy/tree/f75c3b4e6da939f0f1d6f02e06c6fa47ad55fc57/mapproxy/service) · [Apache-2.0](LICENSE)
