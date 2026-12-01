# m3u8-media-segments

[English](#english) · [日本語](#日本語)

## English

Read an HLS media segment list. The reference is `m3u8.loads`. Pairs EXTINF durations and titles with the following URI in simple media playlists. Other comment lines are skipped.

From the workspace root

```sh
cargo run --locked -p m3u8-media-segments
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"playlist":"#EXTM3U\n#EXTINF:3.5,Opening\nintro.ts\n#EXTINF:6.0,Tea\ntea.ts\n#EXT-X-ENDLIST"}' \
  http://127.0.0.1:8381/media-segments
```

Example response

```json
[[3.5,"Opening","intro.ts"],[6.0,"Tea","tea.ts"]]
```

Use `BIND_ADDR` to set the listen address or call `m3u8_media_segments::media_segments` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port m3u8-media-segments` to check this endpoint against Python.

[m3u8 6.0.0](https://pypi.org/project/m3u8/6.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HLSメディアセグメントを抽出。Python原版の `m3u8.loads` に対応します。EXTINFの長さ・タイトルと次のURIを組にします。その他のコメント行は読み飛ばします。

ワークスペースのルートで起動

```sh
cargo run --locked -p m3u8-media-segments
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"playlist":"#EXTM3U\n#EXTINF:3.5,Opening\nintro.ts\n#EXTINF:6.0,Tea\ntea.ts\n#EXT-X-ENDLIST"}' \
  http://127.0.0.1:8381/media-segments
```

応答例

```json
[[3.5,"Opening","intro.ts"],[6.0,"Tea","tea.ts"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `m3u8_media_segments::media_segments` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port m3u8-media-segments` を付けると単体で検証できます。

[m3u8 6.0.0](https://pypi.org/project/m3u8/6.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
