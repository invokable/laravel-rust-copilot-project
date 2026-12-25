# laravel-rust-copilot-project

[laravel-rust-copilot](https://github.com/invokable/laravel-rust-copilot)
を [Laravel for Rust](https://laravel.com/rust) プロジェクトに導入し、
コンソールコマンドで GitHub Copilot にプロンプトを送って結果を表示する
最小プロジェクトです。Laravel Cloud での動作確認用で、デモとして公開する
ものではありません（Web 側はプレーンテキストを返すだけです）。

## 構成

- `src/app.rs` — laravel-rust-copilot の登録（2段階）
  1. `CopilotServiceProvider` を providers に追加
  2. `Ai` 設定に `add_provider("copilot", provider_config())` を追加
- `src/console/copilot_ask.rs` — `copilot:ask` コマンド
- `src/routes.rs` — `/` とヘルスチェック `/up` のみ

データベース・フロントエンド・キューは使っていません。

## ローカルで動かす

前提: Rust 1.99 以降。Linux ではビルドに OpenSSL 3 の開発ファイル
（Debian/Ubuntu の `libssl-dev`）が必要です。Copilot ランタイムは
公式 SDK に同梱されるため、追加の同梱手順はありません。

```shell
cp .env.example .env
# .env の COPILOT_GITHUB_TOKEN に Copilot が使える GitHub トークンを設定
cargo run -- copilot:ask "Laravel for Rust を一言で説明して"
```

`copilot:ask` は既定で最安ティア（`COPILOT_MODEL_CHEAPEST`、既定
`gpt-6-luna`）を使います。モデルを指定する場合は `--model` を付けます。

```shell
cargo run -- copilot:ask "こんにちは" --model gpt-6-luna
```

実行のたびに Copilot サブスクリプションの AI クレジットを消費します
（Copilot CLI と同じ枠）。

## 環境変数

| 環境変数 | 意味 | 既定 |
| --- | --- | --- |
| `AI_PROVIDER` | 既定の AI テキストプロバイダー | `copilot` を設定 |
| `COPILOT_GITHUB_TOKEN` | Copilot が使える GitHub トークン | ambient 認証（ローカルでは CLI ログイン等） |
| `COPILOT_MODEL` | balanced ティアのモデル | `auto` |
| `COPILOT_MODEL_CHEAPEST` | cheapest ティアのモデル（`copilot:ask` が使用） | `gpt-6-luna` |
| `COPILOT_MODEL_SMARTEST` | smartest ティアのモデル | `gpt-6.2-astra` |
| `COPILOT_CONNECTION` | `stdio` / `inprocess` / `tcp` | `stdio` |
| `COPILOT_BASE_DIRECTORY` | ランタイムのセッション状態ディレクトリ | OS 一時ディレクトリ配下 |
| `COPILOT_CLI_PATH` | ランタイム実行ファイル | 同梱ランタイム |

トークンの値はリポジトリにコミットしないでください。Laravel Cloud では
環境変数として設定します。

## Laravel Cloud へデプロイする

1. このリポジトリを GitHub へ push し、Laravel Cloud でアプリケーションを
   作成してリポジトリを接続します。
2. ビルドコマンドに次を設定します（フロントエンドはないため npm は不要。
   libssl-dev は Cloud のビルド環境にある前提です）。同梱ランタイムを
   含む最終リンクが重いため、並列度を落とさないとビルドが最終段階で
   失敗することがあります（原因はログに出ません）。

   ```shell
   CARGO_BUILD_JOBS=2 cargo build --release
   ```

3. デプロイコマンドは不要です（マイグレーションはありません）。
4. 環境変数に `AI_PROVIDER=copilot` と `COPILOT_GITHUB_TOKEN` を設定します。
   `APP_KEY` は Cloud が環境ごとに自動で持ちます。`APP_ENV=production`、
   `APP_DEBUG=false` を確認してください。
5. デプロイ後、環境の Commands タブからコマンドを実行して確認します。
   Cloud はバイナリを PATH に置くため、フルパスは不要です。

   ```shell
   laravel-rust-copilot-project copilot:ask "こんにちは"
   ```

   返答テキストが表示されれば動作確認完了です（AI クレジットを消費します）。

## ライセンス

MIT
