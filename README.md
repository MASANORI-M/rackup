# rackup

Laravel for Rust（Axum / Tokio）で作る Web アプリ。フロントエンドは Inertia + React + TypeScript + Tailwind、DB は PostgreSQL 17。

## 必要なもの

- Rust 1.99 以上
- Node.js と npm
- Docker（開発用の DB と pgAdmin 用）
- [Laravel CLI](https://laravel.com/rust/docs/installation)（`laravel` コマンド）

## 初回セットアップ

```sh
cp .env.example .env     # .env を作り、DB の値などを自分で合わせる
npm install
```

`.env` では、`DATABASE_URL` と `POSTGRES_*` を同じ値に合わせる。パスワードに記号を使う場合、`DATABASE_URL` ではパーセントエンコードが必要。

## 起動手順

```sh
docker compose up -d     # DB（5432）と pgAdmin（5050）を起動（Claude Code では /dev-up）
laravel migrate          # マイグレーションを実行
laravel dev              # アプリ・キュー・Vite を同時に起動
```

| 用途 | URL / ポート |
|---|---|
| アプリ | http://127.0.0.1:8000 |
| pgAdmin | http://localhost:5050（サーバー登録のホストは `db`、ポートは `5432`） |
| PostgreSQL | 127.0.0.1:5432 |

## 開発中の確認

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
```

## 参考

- [Laravel for Rust ドキュメント](https://laravel.com/rust/docs)
- 同梱ドキュメントの場所: `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`

## ライセンス

[MIT](LICENSE.md)
