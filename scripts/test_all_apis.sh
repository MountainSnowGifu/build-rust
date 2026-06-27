#!/usr/bin/env bash
# 全APIの使い方をまとめた実行例
# 事前にサーバーを起動しておくこと: cargo make run (または cargo run --bin app)
set -euo pipefail

HOST="${HOST:-http://localhost:8080}"

############################################
# Health
############################################

echo "## GET /api/v1/health"
curl -s "${HOST}/api/v1/health" -w "\nHTTP %{http_code}\n"

echo
echo "## GET /api/v1/health/db"
curl -s "${HOST}/api/v1/health/db" -w "\nHTTP %{http_code}\n"

############################################
# Users
############################################

echo
echo "## GET /api/v1/users/me"
curl -s "${HOST}/api/v1/users/me" -w "\nHTTP %{http_code}\n"

echo
echo "## GET /api/v1/users"
curl -s "${HOST}/api/v1/users" -w "\nHTTP %{http_code}\n"

echo
echo "## POST /api/v1/users"
USER_RESPONSE=$(curl -s -X POST "${HOST}/api/v1/users" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "テスト ユーザー",
    "email": "test-user@example.com",
    "password": "password1234"
  }')
echo "$USER_RESPONSE"

USER_ID=$(echo "$USER_RESPONSE" | jq -r '.id')

echo
echo "## PUT /api/v1/users/${USER_ID}/role"
curl -s -X PUT "${HOST}/api/v1/users/${USER_ID}/role" \
  -H "Content-Type: application/json" \
  -d '{
    "role": "Admin"
  }' -w "\nHTTP %{http_code}\n"

echo
echo "## PUT /api/v1/users/me/password (現在のパスワードが正しい場合のみ200。例ではダミーの値を使用しているため失敗する想定)"
curl -s -X PUT "${HOST}/api/v1/users/me/password" \
  -H "Content-Type: application/json" \
  -d '{
    "currentPassword": "current-password",
    "newPassword": "new-password1234"
  }' -w "\nHTTP %{http_code}\n"

echo
echo "## DELETE /api/v1/users/${USER_ID}"
curl -s -X DELETE "${HOST}/api/v1/users/${USER_ID}" -w "\nHTTP %{http_code}\n"

############################################
# Design Workers
############################################

echo
echo "## GET /api/v1/design-workers"
curl -s "${HOST}/api/v1/design-workers" -w "\nHTTP %{http_code}\n"

############################################
# Files
############################################

echo
echo "## POST /api/v1/files"
FILE_RESPONSE=$(curl -s -X POST "${HOST}/api/v1/files" \
  -F "file=@scripts/fixtures/model-v2.glb;type=model/gltf-binary")
echo "$FILE_RESPONSE"

FILE_ID=$(echo "$FILE_RESPONSE" | jq -r '.fileId')
FILE_NAME=$(echo "$FILE_RESPONSE" | jq -r '.fileName')
FILE_CONTENT_TYPE=$(echo "$FILE_RESPONSE" | jq -r '.contentType')
FILE_SIZE_BYTES=$(echo "$FILE_RESPONSE" | jq -r '.sizeBytes')
FILE_STORAGE_KEY=$(echo "$FILE_RESPONSE" | jq -r '.storageKey')

############################################
# Design Requests
############################################

echo
echo "## POST /api/v1/design-requests (POST /api/v1/files でアップロードしたファイルを添付)"
RESPONSE=$(curl -s -X POST "${HOST}/api/v1/design-requests" \
  -H "Content-Type: application/json" \
  -d '{
  "requester": {
    "userId": "usr_01JX8P4K7M2N6Q9R3T5V",
    "employeeId": "EMP-01234",
    "department": "営業企画部",
    "name": "設計 太郎",
    "email": "taro@internal.example.com",
    "extension": "1234"
  },
  "design": {
    "designType": "建築設計",
    "projectName": "新社屋レイアウト設計",
    "purpose": "従業員の増員に伴い、新社屋の執務スペースを設計するため。",
    "requirements": "執務席50席、会議室3室、オンライン会議用の個室4室を設けてください。バリアフリーにも対応してください。",
    "dimensions": "延床面積 500平方メートル",
    "budget": "100万円以内",
    "preferredDeadline": "2026-09-30",
    "notes": "既存のブランドガイドラインに沿った内装を希望します。"
  },
  "attachments": [
    {
      "fileId": "'"${FILE_ID}"'",
      "fileName": "'"${FILE_NAME}"'",
      "contentType": "'"${FILE_CONTENT_TYPE}"'",
      "sizeBytes": '"${FILE_SIZE_BYTES}"',
      "storageKey": "'"${FILE_STORAGE_KEY}"'"
    }
  ],
  "metadata": {
    "source": "web",
    "submittedAt": "2026-06-13T10:30:00+09:00",
    "locale": "ja-JP",
    "timeZone": "Asia/Tokyo"
  }
}')

echo "$RESPONSE"

DESIGN_REQUEST_ID=$(echo "$RESPONSE" | jq -r '.designRequestId')

echo
echo "## GET /api/v1/design-requests/${DESIGN_REQUEST_ID}"
curl -s "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}" -w "\nHTTP %{http_code}\n"

echo
echo "## GET /api/v1/design-requests"
curl -s "${HOST}/api/v1/design-requests" -w "\nHTTP %{http_code}\n"

echo
echo "## GET /api/v1/design-requests/${DESIGN_REQUEST_ID}/attachments/${FILE_ID}"
curl -s -o /tmp/attachment_download -D - "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}/attachments/${FILE_ID}" -w "\nHTTP %{http_code}\n"

echo
echo "## PUT /api/v1/design-requests/${DESIGN_REQUEST_ID}/assignee"
curl -s -X PUT "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}/assignee" \
  -H "Content-Type: application/json" \
  -d '{
    "assigneeUserId": "usr_01JX8WORKER001"
  }' -w "\nHTTP %{http_code}\n"

echo
echo "## PATCH /api/v1/design-requests/${DESIGN_REQUEST_ID}/work"
curl -s -X PATCH "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}/work" \
  -H "Content-Type: application/json" \
  -d '{
    "status": "IN_PROGRESS",
    "progressPercent": 70,
    "note": "基本モデルが完成しました。家具配置を調整中です。"
  }' -w "\nHTTP %{http_code}\n"

echo
echo "## POST /api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables"
DELIVERABLE_RESPONSE=$(curl -s -X POST "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables" \
  -F "file=@scripts/fixtures/model-v2.glb;type=model/gltf-binary")
echo "$DELIVERABLE_RESPONSE"

DELIVERABLE_ID=$(echo "$DELIVERABLE_RESPONSE" | jq -r '.deliverableId')

echo
echo "## GET /api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables/${DELIVERABLE_ID}/download"
curl -s -o /tmp/deliverable_download -D - "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables/${DELIVERABLE_ID}/download" -w "\nHTTP %{http_code}\n"

echo
echo "## DELETE /api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables/${DELIVERABLE_ID}"
curl -s -X DELETE "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables/${DELIVERABLE_ID}" -w "\nHTTP %{http_code}\n"

echo
echo "## POST /api/v1/design-requests (キャンセル/削除確認用に別件を作成)"
SECOND_RESPONSE=$(curl -s -X POST "${HOST}/api/v1/design-requests" \
  -H "Content-Type: application/json" \
  -d '{
  "requester": {
    "userId": "usr_01JX8P4K7M2N6Q9R3T5V",
    "employeeId": "EMP-01234",
    "department": "営業企画部",
    "name": "設計 太郎",
    "email": "taro@internal.example.com",
    "extension": "1234"
  },
  "design": {
    "designType": "サイン設計",
    "projectName": "受付サイン改修",
    "purpose": "受付サインの老朽化対応のため。",
    "requirements": "既存サイズに合わせて新規デザインを作成してください。",
    "dimensions": "幅1200mm x 高さ800mm",
    "budget": "20万円以内",
    "preferredDeadline": "2026-08-31",
    "notes": ""
  },
  "attachments": [],
  "metadata": {
    "source": "web",
    "submittedAt": "2026-06-13T10:30:00+09:00",
    "locale": "ja-JP",
    "timeZone": "Asia/Tokyo"
  }
}')
echo "$SECOND_RESPONSE"

SECOND_DESIGN_REQUEST_ID=$(echo "$SECOND_RESPONSE" | jq -r '.designRequestId')

echo
echo "## POST /api/v1/design-requests/${SECOND_DESIGN_REQUEST_ID}/cancel"
curl -s -X POST "${HOST}/api/v1/design-requests/${SECOND_DESIGN_REQUEST_ID}/cancel" \
  -H "Content-Type: application/json" \
  -d '{
    "reason": "仕様変更のため"
  }' -w "\nHTTP %{http_code}\n"

echo
echo "## GET /api/v1/design-requests/${SECOND_DESIGN_REQUEST_ID} (キャンセル後)"
curl -s "${HOST}/api/v1/design-requests/${SECOND_DESIGN_REQUEST_ID}" -w "\nHTTP %{http_code}\n"

echo
echo "## POST /api/v1/design-requests (削除確認用に別件を作成)"
THIRD_RESPONSE=$(curl -s -X POST "${HOST}/api/v1/design-requests" \
  -H "Content-Type: application/json" \
  -d '{
  "requester": {
    "userId": "usr_01JX8P4K7M2N6Q9R3T5V",
    "employeeId": "EMP-01234",
    "department": "営業企画部",
    "name": "設計 太郎",
    "email": "taro@internal.example.com",
    "extension": "1234"
  },
  "design": {
    "designType": "サイン設計",
    "projectName": "テスト用に作成（削除予定）",
    "purpose": "削除APIの動作確認のため。",
    "requirements": "削除APIの動作確認のため。",
    "dimensions": "",
    "budget": "",
    "preferredDeadline": null,
    "notes": ""
  },
  "attachments": [],
  "metadata": {
    "source": "web",
    "submittedAt": "2026-06-13T10:30:00+09:00",
    "locale": "ja-JP",
    "timeZone": "Asia/Tokyo"
  }
}')
echo "$THIRD_RESPONSE"

THIRD_DESIGN_REQUEST_ID=$(echo "$THIRD_RESPONSE" | jq -r '.designRequestId')

echo
echo "## DELETE /api/v1/design-requests/${THIRD_DESIGN_REQUEST_ID} (未着手のため削除可能)"
curl -s -X DELETE "${HOST}/api/v1/design-requests/${THIRD_DESIGN_REQUEST_ID}" -w "\nHTTP %{http_code}\n"

echo
echo "## DELETE /api/v1/design-requests/${DESIGN_REQUEST_ID} (着手済みのため削除不可、422になる想定)"
curl -s -X DELETE "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}" -w "\nHTTP %{http_code}\n"
