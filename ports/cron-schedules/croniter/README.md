# croniter-match

[English](#english) · [日本語](#日本語)

## English

Match a clock minute against a five-field cron schedule. The reference is `croniter.match`. Uses naive YYYY-MM-DD HH:MM timestamps. Fields support *, single integers and comma lists; minutes and hours also allow */step. Weekdays use Sunday=0 or 7. Restricted day fields use OR.

From the workspace root

```sh
cargo run --locked -p croniter-match
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"schedule":"*/15 9 * * 1,2,3,4,5","time":"2024-06-03 09:30"}' \
  http://127.0.0.1:8131/matches
```

Example response

```json
true
```

Use `BIND_ADDR` to set the listen address or call `croniter_match::matches` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port croniter-match` to check this endpoint against Python.

[croniter 7.0.0](https://pypi.org/project/croniter/7.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

5フィールドのcron式と指定時刻を照合。Python原版の `croniter.match` に対応します。タイムゾーンなしのYYYY-MM-DD HH:MMを対象に、*・単一の数値・カンマ列を扱います。分・時は */step にも対応します。日曜は0または7、日と曜日を両方指定した場合はORです。

ワークスペースのルートで起動

```sh
cargo run --locked -p croniter-match
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"schedule":"*/15 9 * * 1,2,3,4,5","time":"2024-06-03 09:30"}' \
  http://127.0.0.1:8131/matches
```

応答例

```json
true
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `croniter_match::matches` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port croniter-match` を付けると単体で検証できます。

[croniter 7.0.0](https://pypi.org/project/croniter/7.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
