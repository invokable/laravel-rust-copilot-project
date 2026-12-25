# AGENTS.md

laravel-rust-copilot の Laravel Cloud 動作確認用プロジェクトです。
デモ公開はしません。Web 側は最小限（`/` と `/up` のみ）で、本体は
`copilot:ask` コンソールコマンドです。

- パッケージは crates.io 公開版 `laravel-rust-copilot = "0.1.0"` を使います。
- `copilot:ask` の実行は AI クレジットを消費します。実接続での実行は
  ユーザーの確認を取ってからにしてください。
- 認証情報（`COPILOT_GITHUB_TOKEN` 等）の値をコミット・ログ・PR本文に
  出さないでください。
- 設計判断・環境変数名の正は laravel-rust-copilot 本体と Go 版
  （invokable/laravel-go-copilot）です。
