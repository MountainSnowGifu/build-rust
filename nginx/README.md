# NGINX 設定ガイド

添付ファイル・成果物のダウンロードを NGINX の X-Accel-Redirect で配信するための設定手順です。

## 仕組み

```
クライアント
  │
  ▼
NGINX (ポート 80)
  │  通常のAPIリクエストはアプリにプロキシ
  │
  ▼
Rust アプリ (ポート 8080)
  │  認証・認可チェック後、ファイルのメタデータを DB から取得
  │  X-Accel-Redirect ヘッダーを付けてレスポンス
  │
  ▼
NGINX (X-Accel-Redirect を受け取り、ファイルを直接配信)
  │
  ▼
クライアント (ファイル受信)
```

アプリはファイルをメモリに読み込まず、NGINX が直接ファイルシステムからクライアントへ送信します。

## ディレクトリ構成

```
/app/                        ← アプリの実行ディレクトリ（alias の起点）
  data/
    app.db
    deliverables/
      <deliverable_id>_<file_name>
```

## 設定ファイルの配置

`nginx/app.conf` をサーバーにコピーします。

```bash
cp nginx/app.conf /etc/nginx/conf.d/app.conf
```

## `app.conf` の編集

`alias` をアプリの実際の実行ディレクトリに変更します。

```nginx
location /internal-files/ {
    internal;
    alias /app/;  # ← 実際のパスに変更する
}
```

例えばアプリが `/home/deploy/rust-app/` で動いている場合:

```nginx
location /internal-files/ {
    internal;
    alias /home/deploy/rust-app/;
}
```

## アプリの環境変数

NGINX を使う場合は、アプリ起動時に以下の環境変数を設定します。

```bash
NGINX_ACCEL_REDIRECT_BASE=/internal-files
```

`/internal-files` は `app.conf` の `location /internal-files/` と一致させてください。

## NGINX の起動・再起動

```bash
# 設定ファイルの文法チェック
nginx -t

# 反映（ダウンタイムなし）
nginx -s reload

# 初回起動
systemctl start nginx
```

## 動作確認

ダウンロード API を叩いたとき、レスポンスヘッダーに以下が含まれていれば正常です。

```
X-Accel-Redirect: /internal-files/data/deliverables/<id>_<file_name>
```

NGINX のアクセスログでファイルが配信されていることも確認できます。

```bash
tail -f /var/log/nginx/access.log
```

## 開発環境（NGINX なし）

`NGINX_ACCEL_REDIRECT_BASE` を設定しなければ、アプリがファイルを直接読み込んで返すフォールバック動作になります。NGINX なしでも開発できます。

```bash
# 環境変数を設定しない = フォールバック動作
DATABASE_PATH=data/app.db JWT_SECRET=dev-secret cargo run
```
