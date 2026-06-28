# API エンドポイント仕様

ベースパス: `/api/v1`  
Content-Type: `application/json`（ファイル系は `multipart/form-data`）

## 認証

認証が必要なエンドポイントは `Authorization: Bearer <token>` ヘッダーが必須。  
`[Admin]` マークのエンドポイントは Admin ロールのみ利用可能。

---

## Health

### GET `/api/v1/health`

サーバーの死活確認。

- **認証**: 不要
- **レスポンス**: `200 OK`（bodyなし）

---

### GET `/api/v1/health/db`

DB接続確認。

- **認証**: 不要
- **レスポンス**: `200 OK` / `500 Internal Server Error`（bodyなし）

---

## Auth

### POST `/api/v1/auth/login`

ログインしてアクセストークンを取得する。

- **認証**: 不要

**リクエスト**

| フィールド | 型 | 必須 | 説明 |
|-----------|-----|------|------|
| email | string | ✓ | メールアドレス形式 |
| password | string | ✓ | 1文字以上 |

```json
{
  "email": "yamada@example.com",
  "password": "P@ssw0rd123"
}
```

**レスポンス** `200 OK`

```json
{
  "accessToken": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJhMWIyYzNkNC1lNWY2LTc4OTAtYWJjZC1lZjEyMzQ1Njc4OTAiLCJyb2xlIjoiYWRtaW4iLCJleHAiOjE3NTEwOTk2MDB9.abc123",
  "tokenType": "Bearer",
  "expiresIn": 3600
}
```

---

### POST `/api/v1/auth/logout`

ログアウトする。

- **認証**: 必要
- **レスポンス**: `204 No Content`

---

## User

### GET `/api/v1/users/me`

ログイン中のユーザー自身の情報を取得する。

- **認証**: 必要

**レスポンス** `200 OK`

```json
{
  "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "name": "山田 太郎",
  "email": "yamada@example.com",
  "role": "user"
}
```

---

### PUT `/api/v1/users/me/password`

ログイン中のユーザー自身のパスワードを変更する。

- **認証**: 必要

**リクエスト**

| フィールド | 型 | 必須 | 説明 |
|-----------|-----|------|------|
| currentPassword | string | ✓ | 現在のパスワード（1文字以上） |
| newPassword | string | ✓ | 新しいパスワード（1文字以上） |

```json
{
  "currentPassword": "OldP@ssw0rd",
  "newPassword": "NewP@ssw0rd456"
}
```

**レスポンス**: `200 OK`（bodyなし）

---

### GET `/api/v1/users/me/design-requests`

ログイン中のユーザーが依頼したデザインリクエスト一覧を取得する。

- **認証**: 必要

**レスポンス** `200 OK`

```json
{
  "items": [
    {
      "designRequestId": "d1e2f3a4-b5c6-7890-def0-123456789abc",
      "requester": {
        "userId": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
        "employeeId": "EMP001",
        "department": "営業部",
        "name": "山田 太郎",
        "email": "yamada@example.com",
        "extension": "1234"
      },
      "design": {
        "designType": "バナー",
        "projectName": "春のキャンペーン",
        "purpose": "SNS広告用",
        "requirements": "明るい雰囲気で桜をモチーフにしてください",
        "dimensions": "1200x628px",
        "budget": "50000円",
        "preferredDeadline": "2026-07-31",
        "notes": "ロゴ色は赤系でお願いします"
      },
      "attachments": [
        {
          "fileId": "f1a2b3c4-d5e6-7890-fabc-def012345678",
          "fileName": "reference.png",
          "contentType": "image/png",
          "sizeBytes": 102400,
          "storageKey": "data/attachments/f1a2b3c4_reference.png"
        }
      ],
      "deliverables": [],
      "metadata": {
        "source": "web",
        "submittedAt": "2026-06-28T10:00:00Z",
        "locale": "ja-JP",
        "timeZone": "Asia/Tokyo"
      },
      "assigneeUserId": null,
      "status": "NOT_STARTED",
      "cancelReason": null,
      "cancelledAt": null
    }
  ]
}
```

---

### GET `/api/v1/users` `[Admin]`

全ユーザーの一覧を取得する。

- **認証**: 必要（Adminのみ）

**レスポンス** `200 OK`

```json
{
  "items": [
    {
      "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
      "name": "山田 太郎",
      "email": "yamada@example.com",
      "role": "user"
    },
    {
      "id": "b2c3d4e5-f6a7-8901-bcde-f01234567891",
      "name": "管理者",
      "email": "admin@example.com",
      "role": "admin"
    }
  ]
}
```

---

### POST `/api/v1/users` `[Admin]`

新しいユーザーを登録する。

- **認証**: 必要（Adminのみ）

**リクエスト**

| フィールド | 型 | 必須 | 説明 |
|-----------|-----|------|------|
| name | string | ✓ | 1文字以上 |
| email | string | ✓ | メールアドレス形式 |
| password | string | ✓ | 1文字以上 |

```json
{
  "name": "佐藤 花子",
  "email": "sato@example.com",
  "password": "InitialP@ss789"
}
```

**レスポンス** `200 OK`

```json
{
  "id": "c3d4e5f6-a7b8-9012-cdef-012345678902",
  "name": "佐藤 花子",
  "email": "sato@example.com",
  "role": "user"
}
```

---

### DELETE `/api/v1/users/:user_id` `[Admin]`

指定したユーザーを削除する。

- **認証**: 必要（Adminのみ）
- **パスパラメータ**: `user_id` (UUID)

**リクエスト例**

```
DELETE /api/v1/users/c3d4e5f6-a7b8-9012-cdef-012345678902
```

**レスポンス**: `200 OK`（bodyなし）

---

### PUT `/api/v1/users/:user_id/role` `[Admin]`

指定したユーザーのロールを変更する。

- **認証**: 必要（Adminのみ）
- **パスパラメータ**: `user_id` (UUID)

**リクエスト**

| フィールド | 型 | 必須 | 説明 |
|-----------|-----|------|------|
| role | string | ✓ | `"admin"` または `"user"` |

```json
{
  "role": "admin"
}
```

**レスポンス**: `200 OK`（bodyなし）

---

## Design Request

### GET `/api/v1/design-requests`

全デザインリクエストの一覧を取得する。

- **認証**: 必要

**レスポンス** `200 OK`

```json
{
  "items": [
    {
      "designRequestId": "d1e2f3a4-b5c6-7890-def0-123456789abc",
      "requester": {
        "userId": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
        "employeeId": "EMP001",
        "department": "営業部",
        "name": "山田 太郎",
        "email": "yamada@example.com",
        "extension": "1234"
      },
      "design": {
        "designType": "バナー",
        "projectName": "春のキャンペーン",
        "purpose": "SNS広告用",
        "requirements": "明るい雰囲気で桜をモチーフにしてください",
        "dimensions": "1200x628px",
        "budget": "50000円",
        "preferredDeadline": "2026-07-31",
        "notes": "ロゴ色は赤系でお願いします"
      },
      "attachments": [
        {
          "fileId": "f1a2b3c4-d5e6-7890-fabc-def012345678",
          "fileName": "reference.png",
          "contentType": "image/png",
          "sizeBytes": 102400,
          "storageKey": "data/attachments/f1a2b3c4_reference.png"
        }
      ],
      "deliverables": [
        {
          "deliverableId": "e2f3a4b5-c6d7-8901-efab-c01234567890",
          "fileName": "banner_v1.png",
          "contentType": "image/png",
          "sizeBytes": 512000,
          "uploadedBy": {
            "userId": "b2c3d4e5-f6a7-8901-bcde-f01234567891",
            "name": "田中 花子"
          },
          "uploadedAt": "2026-06-29T09:00:00Z"
        }
      ],
      "metadata": {
        "source": "web",
        "submittedAt": "2026-06-28T10:00:00Z",
        "locale": "ja-JP",
        "timeZone": "Asia/Tokyo"
      },
      "assigneeUserId": "b2c3d4e5-f6a7-8901-bcde-f01234567891",
      "status": "IN_PROGRESS",
      "cancelReason": null,
      "cancelledAt": null
    }
  ]
}
```

---

### POST `/api/v1/design-requests`

デザインリクエストを新規登録する。

- **認証**: 必要

**リクエスト**

| フィールド | 型 | 必須 | 説明 |
|-----------|-----|------|------|
| requester.employeeId | string | ✓ | 社員ID |
| requester.department | string | ✓ | 部署名 |
| requester.name | string | ✓ | 依頼者氏名 |
| requester.email | string | ✓ | メールアドレス形式 |
| requester.extension | string | ✓ | 内線番号 |
| design.designType | string | ✓ | デザイン種別 |
| design.projectName | string | ✓ | プロジェクト名 |
| design.purpose | string | ✓ | 目的・用途 |
| design.requirements | string | ✓ | 要件・要望 |
| design.dimensions | string | | サイズ・寸法 |
| design.budget | string | | 予算 |
| design.preferredDeadline | string (YYYY-MM-DD) | | 希望納期 |
| design.notes | string | | 備考 |
| attachments[].fileId | string (UUID) | ✓ | `/api/v1/files` でアップロード済みのID |
| attachments[].fileName | string | ✓ | ファイル名 |
| attachments[].contentType | string | ✓ | MIMEタイプ |
| attachments[].sizeBytes | integer (≥0) | ✓ | ファイルサイズ（バイト） |
| attachments[].storageKey | string | ✓ | ストレージキー |
| metadata.source | string | ✓ | 送信元（例: "web"） |
| metadata.locale | string | ✓ | ロケール（例: "ja-JP"） |
| metadata.timeZone | string | ✓ | タイムゾーン（例: "Asia/Tokyo"） |

```json
{
  "requester": {
    "employeeId": "EMP001",
    "department": "営業部",
    "name": "山田 太郎",
    "email": "yamada@example.com",
    "extension": "1234"
  },
  "design": {
    "designType": "バナー",
    "projectName": "春のキャンペーン",
    "purpose": "SNS広告用",
    "requirements": "明るい雰囲気で桜をモチーフにしてください",
    "dimensions": "1200x628px",
    "budget": "50000円",
    "preferredDeadline": "2026-07-31",
    "notes": "ロゴ色は赤系でお願いします"
  },
  "attachments": [
    {
      "fileId": "f1a2b3c4-d5e6-7890-fabc-def012345678",
      "fileName": "reference.png",
      "contentType": "image/png",
      "sizeBytes": 102400,
      "storageKey": "data/attachments/f1a2b3c4_reference.png"
    }
  ],
  "metadata": {
    "source": "web",
    "locale": "ja-JP",
    "timeZone": "Asia/Tokyo"
  }
}
```

> `metadata.submittedAt` はサーバー受信時刻を自動設定するため、リクエストに含める必要はありません。

**レスポンス** `201 Created`

```json
{
  "designRequestId": "d1e2f3a4-b5c6-7890-def0-123456789abc",
  "requester": {
    "userId": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
    "employeeId": "EMP001",
    "department": "営業部",
    "name": "山田 太郎",
    "email": "yamada@example.com",
    "extension": "1234"
  },
  "design": {
    "designType": "バナー",
    "projectName": "春のキャンペーン",
    "purpose": "SNS広告用",
    "requirements": "明るい雰囲気で桜をモチーフにしてください",
    "dimensions": "1200x628px",
    "budget": "50000円",
    "preferredDeadline": "2026-07-31",
    "notes": "ロゴ色は赤系でお願いします"
  },
  "attachments": [
    {
      "fileId": "f1a2b3c4-d5e6-7890-fabc-def012345678",
      "fileName": "reference.png",
      "contentType": "image/png",
      "sizeBytes": 102400,
      "storageKey": "data/attachments/f1a2b3c4_reference.png"
    }
  ],
  "deliverables": [],
  "metadata": {
    "source": "web",
    "submittedAt": "2026-06-28T10:00:00Z",
    "locale": "ja-JP",
    "timeZone": "Asia/Tokyo"
  },
  "assigneeUserId": null,
  "status": "NOT_STARTED",
  "cancelReason": null,
  "cancelledAt": null
}
```

---

### GET `/api/v1/design-requests/:design_request_id`

指定したデザインリクエストの詳細を取得する。

- **認証**: 必要
- **パスパラメータ**: `design_request_id` (UUID)

**リクエスト例**

```
GET /api/v1/design-requests/d1e2f3a4-b5c6-7890-def0-123456789abc
```

**レスポンス** `200 OK`

```json
{
  "designRequestId": "d1e2f3a4-b5c6-7890-def0-123456789abc",
  "requester": {
    "userId": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
    "employeeId": "EMP001",
    "department": "営業部",
    "name": "山田 太郎",
    "email": "yamada@example.com",
    "extension": "1234"
  },
  "design": {
    "designType": "バナー",
    "projectName": "春のキャンペーン",
    "purpose": "SNS広告用",
    "requirements": "明るい雰囲気で桜をモチーフにしてください",
    "dimensions": "1200x628px",
    "budget": "50000円",
    "preferredDeadline": "2026-07-31",
    "notes": "ロゴ色は赤系でお願いします"
  },
  "attachments": [
    {
      "fileId": "f1a2b3c4-d5e6-7890-fabc-def012345678",
      "fileName": "reference.png",
      "contentType": "image/png",
      "sizeBytes": 102400,
      "storageKey": "data/attachments/f1a2b3c4_reference.png"
    }
  ],
  "deliverables": [],
  "metadata": {
    "source": "web",
    "submittedAt": "2026-06-28T10:00:00Z",
    "locale": "ja-JP",
    "timeZone": "Asia/Tokyo"
  },
  "assigneeUserId": null,
  "status": "NOT_STARTED",
  "cancelReason": null,
  "cancelledAt": null
}
```

---

### DELETE `/api/v1/design-requests/:design_request_id` `[Admin]`

指定したデザインリクエストを削除する。

- **認証**: 必要（Adminのみ）
- **パスパラメータ**: `design_request_id` (UUID)

**リクエスト例**

```
DELETE /api/v1/design-requests/d1e2f3a4-b5c6-7890-def0-123456789abc
```

**レスポンス**: `204 No Content`

---

### PUT `/api/v1/design-requests/:design_request_id/assignee` `[Admin]`

デザインリクエストに担当者（デザインワーカー）を割り当てる。

- **認証**: 必要（Adminのみ）
- **パスパラメータ**: `design_request_id` (UUID)

**リクエスト**

| フィールド | 型 | 必須 | 説明 |
|-----------|-----|------|------|
| assigneeUserId | string (UUID) | ✓ | 担当者のユーザーID |

```json
{
  "assigneeUserId": "b2c3d4e5-f6a7-8901-bcde-f01234567891"
}
```

**レスポンス**: `200 OK`（bodyなし）

---

### PATCH `/api/v1/design-requests/:design_request_id/work` `[Admin]`

デザインリクエストの作業進捗・ステータスを更新する。

- **認証**: 必要（Adminのみ）
- **パスパラメータ**: `design_request_id` (UUID)

**リクエスト**

| フィールド | 型 | 必須 | 説明 |
|-----------|-----|------|------|
| status | string | ✓ | ステータス: `NOT_STARTED` / `RECEIVED` / `IN_PROGRESS` / `WAITING_REVIEW` / `COMPLETED` / `CANCELLED` |
| progressPercent | integer (0〜100) | ✓ | 進捗率 |
| note | string | | 作業メモ |

```json
{
  "status": "IN_PROGRESS",
  "progressPercent": 50,
  "note": "ラフ案を作成中です"
}
```

**レスポンス** `200 OK`

```json
{
  "designRequestId": "d1e2f3a4-b5c6-7890-def0-123456789abc",
  "status": "IN_PROGRESS",
  "progressPercent": 50,
  "note": "ラフ案を作成中です",
  "updatedAt": "2026-06-28T11:30:00Z"
}
```

---

### POST `/api/v1/design-requests/:design_request_id/cancel` `[Admin]`

デザインリクエストをキャンセルする。

- **認証**: 必要（Adminのみ）
- **パスパラメータ**: `design_request_id` (UUID)

**リクエスト**

| フィールド | 型 | 必須 | 説明 |
|-----------|-----|------|------|
| reason | string | ✓ | キャンセル理由（1文字以上） |

```json
{
  "reason": "予算都合により本プロジェクトが中止となりました"
}
```

**レスポンス** `200 OK`

```json
{
  "id": "d1e2f3a4-b5c6-7890-def0-123456789abc",
  "status": "CANCELLED",
  "cancelledAt": "2026-06-28T12:00:00Z"
}
```

---

### GET `/api/v1/design-requests/:design_request_id/attachments/:file_id`

デザインリクエストの添付ファイルをダウンロードする。

- **認証**: 必要
- **パスパラメータ**:
  - `design_request_id` (UUID)
  - `file_id` (string)

**リクエスト例**

```
GET /api/v1/design-requests/d1e2f3a4-b5c6-7890-def0-123456789abc/attachments/f1a2b3c4-d5e6-7890-fabc-def012345678
```

**レスポンス** `200 OK`

```
Content-Type: image/png
Content-Disposition: attachment; filename*=UTF-8''reference.png

<バイナリデータ>
```

> NGINX環境では `X-Accel-Redirect` ヘッダーで内部リダイレクトし、Axumからファイルを直接送出しない。

> 成果物をアップロードした担当者がその後削除された場合、`uploadedBy.name` は `"(deleted)"` になる。

---

### POST `/api/v1/design-requests/:design_request_id/deliverables` `[Admin]`

デザインリクエストに成果物ファイルをアップロードする。

- **認証**: 必要（Adminのみ）
- **パスパラメータ**: `design_request_id` (UUID)
- **Content-Type**: `multipart/form-data`
- **制限**: ファイルサイズ 10 MB 以下

**リクエスト例**

```
POST /api/v1/design-requests/d1e2f3a4-b5c6-7890-def0-123456789abc/deliverables
Content-Type: multipart/form-data; boundary=----FormBoundary

------FormBoundary
Content-Disposition: form-data; name="file"; filename="banner_v1.png"
Content-Type: image/png

<バイナリデータ>
------FormBoundary--
```

**レスポンス** `201 Created`

```json
{
  "deliverableId": "e2f3a4b5-c6d7-8901-efab-c01234567890",
  "fileName": "banner_v1.png",
  "contentType": "image/png",
  "sizeBytes": 512000,
  "uploadedBy": {
    "userId": "b2c3d4e5-f6a7-8901-bcde-f01234567891",
    "name": "田中 花子"
  },
  "uploadedAt": "2026-06-29T09:00:00Z"
}
```

---

### DELETE `/api/v1/design-requests/:design_request_id/deliverables/:deliverable_id` `[Admin]`

デザインリクエストの成果物を削除する。

- **認証**: 必要（Adminのみ）
- **パスパラメータ**:
  - `design_request_id` (UUID)
  - `deliverable_id` (UUID)

**リクエスト例**

```
DELETE /api/v1/design-requests/d1e2f3a4-b5c6-7890-def0-123456789abc/deliverables/e2f3a4b5-c6d7-8901-efab-c01234567890
```

**レスポンス**: `204 No Content`

---

### GET `/api/v1/design-requests/:design_request_id/deliverables/:deliverable_id/download`

デザインリクエストの成果物ファイルをダウンロードする。

- **認証**: 必要
- **パスパラメータ**:
  - `design_request_id` (UUID)
  - `deliverable_id` (UUID)

**リクエスト例**

```
GET /api/v1/design-requests/d1e2f3a4-b5c6-7890-def0-123456789abc/deliverables/e2f3a4b5-c6d7-8901-efab-c01234567890/download
```

**レスポンス** `200 OK`

```
Content-Type: image/png
Content-Disposition: attachment; filename*=UTF-8''banner_v1.png

<バイナリデータ>
```

> NGINX環境では `X-Accel-Redirect` ヘッダーで内部リダイレクトし、Axumからファイルを直接送出しない。

---

## Design Worker

### GET `/api/v1/design-workers`

デザインワーカー（担当者候補）の一覧を取得する。

- **認証**: 必要

**レスポンス** `200 OK`

```json
{
  "items": [
    {
      "userId": "b2c3d4e5-f6a7-8901-bcde-f01234567891",
      "employeeId": "EMP010",
      "name": "田中 花子",
      "department": "デザイン部",
      "role": "DESIGN_WORKER",
      "active": true,
      "availability": "AVAILABLE",
      "assignedRequestCount": 3,
      "skills": ["バナー", "ロゴ", "チラシ"]
    },
    {
      "userId": "c3d4e5f6-a7b8-9012-cdef-012345678902",
      "employeeId": "EMP011",
      "name": "鈴木 一郎",
      "department": "デザイン部",
      "role": "SENIOR_DESIGNER",
      "active": true,
      "availability": "BUSY",
      "assignedRequestCount": 7,
      "skills": ["UI/UX", "イラスト", "動画"]
    }
  ],
  "total": 2
}
```

> **`role` 取りうる値**: `DESIGN_WORKER` / `SENIOR_DESIGNER` / `LEAD_DESIGNER`
>
> **`availability` 取りうる値**: `AVAILABLE` / `BUSY` / `UNAVAILABLE`

---

## File

### POST `/api/v1/files`

ファイルをアップロードする（デザインリクエスト作成時の添付ファイル事前登録用）。

- **認証**: 必要
- **Content-Type**: `multipart/form-data`
- **制限**: ファイルサイズ 10 MB 以下

**リクエスト例**

```
POST /api/v1/files
Authorization: Bearer eyJhbGci...
Content-Type: multipart/form-data; boundary=----FormBoundary

------FormBoundary
Content-Disposition: form-data; name="file"; filename="reference.png"
Content-Type: image/png

<バイナリデータ>
------FormBoundary--
```

**レスポンス** `201 Created`

```json
{
  "fileId": "f1a2b3c4-d5e6-7890-fabc-def012345678",
  "fileName": "reference.png",
  "contentType": "image/png",
  "sizeBytes": 102400,
  "storageKey": "data/attachments/f1a2b3c4_reference.png",
  "uploadedAt": "2026-06-28T09:55:00Z"
}
```

> 返却された `fileId` と `storageKey` を `POST /api/v1/design-requests` の `attachments` に使用する。
