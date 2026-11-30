# qrgen-api-rs

文字列や URL を、PNG または SVG の QR コードに変換する HTTP API です。実行時に Python や外部サービスは必要ありません。

```sh
cargo run --locked -p qrgen-api-rs
```

別のターミナルで画像を保存します。長い文字列や日本語には JSON での POST も使えます。

```sh
curl --fail --get http://127.0.0.1:8003/qr \
  --data-urlencode 'text=https://example.org/tickets/123' -o ticket.png
curl --fail http://127.0.0.1:8003/qr -H 'Content-Type: application/json' \
  -d '{"text":"東京駅 / 入口","format":"svg","fg":"#152242","bg":"#ffffee"}' -o entrance.svg
```

| 引数 | 意味 | 既定値 |
| --- | --- | --- |
| `text` | 符号化する文字列。必須 | — |
| `format` | `png` または `svg` | `png` |
| `ec` | 誤り訂正レベルの最低値。L、M、Q、H | M |
| `size` | 1モジュールの幅。2〜40ピクセル | 8 |
| `border` | 余白の幅。0〜20モジュール | 4 |
| `fg` / `bg` | 前景色と背景色。各色は `#RRGGBB` | 黒 / 白 |

待受先は `BIND_ADDR`、文字数上限は `MAX_TEXT_LEN`（既定2000）で変更できます。符号化できる長さは文字列の内容と誤り訂正レベルにも依存します。不正な入力や容量超過には 422 を返します。稼働確認は `GET /health` です。

原版から移植したのは通常の QR 生成と稼働確認です。原版の segno は短い入力で Micro QR を選ぶことがあります。Rust 版は通常の QR Code Model 2 を使うため、画像寸法、モジュール配置、圧縮後のバイト列が変わる場合があります。比較テストでは両実装の画像を読み取り、内容・色・余白・倍率を検証します。ロゴ重ね合わせ、Web UI、エラー詳細文の完全一致は対象外です。

移植元は SEN 合同会社の qrgen-api 0.1.0 です。[Python 原版](https://github.com/sen-ltd/qrgen-api/tree/a64b71cd5d5334b5101978818015820cf24af20d) · [MIT ライセンス](LICENSE)
