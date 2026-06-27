#!/usr/bin/env bash
set -euo pipefail

HOST="${HOST:-http://localhost:8080}"

echo "## POST /api/v1/design-requests"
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
      "fileId": "file_01JX8Q2B4C6D8E0F1G3H",
      "fileName": "現況平面図.pdf",
      "contentType": "application/pdf",
      "sizeBytes": 2457600,
      "storageKey": "internal-design-requests/tmp/usr_01JX8P4K7M2N6Q9R3T5V/現況平面図.pdf"
    },
    {
      "fileId": "file_01JX8Q5J7K9L1M3N5P7R",
      "fileName": "参考イメージ.jpg",
      "contentType": "image/jpeg",
      "sizeBytes": 1048576,
      "storageKey": "internal-design-requests/tmp/usr_01JX8P4K7M2N6Q9R3T5V/参考イメージ.jpg"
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
echo "## GET /api/v1/design-workers"
curl -s "${HOST}/api/v1/design-workers" -w "\nHTTP %{http_code}\n"

echo
echo "## PUT /api/v1/design-requests/${DESIGN_REQUEST_ID}/assignee"
curl -s -X PUT "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}/assignee" \
  -H "Content-Type: application/json" \
  -d '{
    "assigneeUserId": "usr_01JX8WORKER001"
  }' -w "\nHTTP %{http_code}\n"

echo
echo "## GET /api/v1/design-requests/${DESIGN_REQUEST_ID} (after assign)"
curl -s "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}" -w "\nHTTP %{http_code}\n"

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
echo "## GET /api/v1/design-requests/${DESIGN_REQUEST_ID} (after work update)"
curl -s "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}" -w "\nHTTP %{http_code}\n"

echo
echo "## POST /api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables"
DELIVERABLE_RESPONSE=$(curl -s -X POST "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables" \
  -F "file=@scripts/fixtures/model-v2.glb;type=model/gltf-binary")
echo "$DELIVERABLE_RESPONSE"

DELIVERABLE_ID=$(echo "$DELIVERABLE_RESPONSE" | jq -r '.deliverableId')

echo
echo "## DELETE /api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables/${DELIVERABLE_ID}"
curl -s -X DELETE "${HOST}/api/v1/design-requests/${DESIGN_REQUEST_ID}/deliverables/${DELIVERABLE_ID}" -w "\nHTTP %{http_code}\n"
