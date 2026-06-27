# 書籍「RustによるWebアプリケーション開発　設計からリリース・運用まで」掲載コード

書籍「[RustによるWebアプリケーション開発　設計からリリース・運用まで](https://www.kspub.co.jp/book/detail/5369579.html)」で取り扱っているWebアプリケーションのソースコードを格納しているリポジトリです。書籍を購入くださった方が実際にコードを動かして確認しやすくなるようにしています。

## リポジトリの構成

書籍では、章を読み進めるごとに徐々にWebアプリケーションを構築していけるようになっています。以下の2つのリポジトリを用意していますので、用途に合わせてご参照ください。

- 実装し始めるための環境を格納した[テンプレートリポジトリ](#テンプレートリポジトリ)
- 章の区切りごとのソースコードを確認するためのリポジトリ（[本リポジトリ](#本リポジトリ)）

### テンプレートリポジトリ

書籍を読みながら自身でコードを書き進めたい方のために、[開発に必要な設定やファイルを事前準備済みのテンプレートリポジトリ](https://github.com/rust-web-app-book/rusty-book-manager-template)を用意していますので、ぜひご利用ください。

- https://github.com/rust-web-app-book/rusty-book-manager-template

テンプレートリポジトリには、書籍上ではソースコードを掲載していないフロントエンドとインフラのコードも格納しています。テンプレートリポジトリ内の以下のディレクトリおよびディレクトリ内の `README.md` をご参照ください。

- フロントエンド：`frontend` ディレクトリ
- インフラ： `infra` ディレクトリ

### 本リポジトリ

本リポジトリでは、書籍の区切り（章・節）ごとのソースコード一式をブランチにて参照できるようにしてあります。[ブランチの一覧](#ブランチの一覧)をご参照ください。

#### ブランチの一覧

- [chapter2](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter2)：2章の終わり時点
- [chapter3](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter3)：3章の終わり時点
- [chapter4](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter4)：4章の終わり時点
- 5章の各節のブランチ
  - [chapter5-2](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter5-2)：5.2節の終わり時点
  - [chapter5-3](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter5-3)：5.3節の終わり時点
  - [chapter5-4](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter5-4)：5.4節の終わり時点
  - [chapter5-5](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter5-5)：5.5節の終わり時点
  - [chapter5-6](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter5-6)：5.6節の終わり時点
  - [chapter5-7](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter5-7)：5.7節の終わり時点
  - [chapter5-8](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter5-8)：5.8節の終わり時点
- [chapter6](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter6)：6章の終わり時点
- [chapter7](https://github.com/rust-web-app-book/rusty-book-manager/tree/chapter7)：7章の終わり時点

## 開発用アカウント

アプリ起動後に使用できる開発用アカウントは以下のとおりです。

| 名前 | メール | パスワード | ロール |
|------|--------|-----------|--------|
| Eleazar Fig | eleazar.fig@example.com | password1234 | Admin |

テストユーザー（Role: User）が必要な場合は、以下のコマンドでシードデータを投入してください。

```bash
sqlite3 data/app.db < scripts/seed_dev.sql
```

| 名前 | メール | パスワード | ロール |
|------|--------|-----------|--------|
| Test User | test.user@example.com | password1234 | User |

> **注意**: これらのパスワードは開発・テスト専用です。本番環境では必ず変更してください。

## 書籍との差分

### errata

書籍の正誤表は[errata](https://github.com/rust-web-app-book/errata)にて公開しております。あわせてご覧ください。

### Rustのバージョンについて

sqlxの特定のバージョンで一部コンパイルエラーが発生することを確認しております。[こちらのIssue](https://github.com/rust-web-app-book/rusty-book-manager/issues/9)にて事象が報告されています。このコンパイルエラーは、本書にて`rust-toolchain.toml`に指定したRust 1.78.0で発生してしまうことがわかっています。

そのためこのリポジトリでは、Rustのバージョンをstable 1.84.0に引き上げる対応を行なっております。なお書籍を読み進められる際も、Rust stable 1.84.0でそのまま問題ありません。
