# API Routes

**Base URL**
- Default: `http://localhost:8080`

**CORS**
- Development defaults allow: `http://localhost:3000`, `http://127.0.0.1:3000`, `http://localhost:5173`, `http://127.0.0.1:5173`
- Override with: `CORS_ALLOWED_ORIGINS=http://localhost:3000,https://your-frontend.example.com`
- To allow all origins temporarily: `CORS_ALLOWED_ORIGINS=*`

**Common Headers**
- `Content-Type: application/json` for JSON requests
- `Authorization: Bearer <JWT>` required for all protected routes

**Auth (Public)**

**POST /api/v1/auth/register**
- Body (JSON):
```json
{
  "username": "string (3-50)",
  "email": "user@example.com",
  "password": "string (8-200)"
}
```

**POST /api/v1/auth/login**
- Body (JSON):
```json
{
  "email": "user@example.com",
  "password": "string (8-200)"
}
```

**POST /api/v1/auth/refresh**
- Body (JSON):
```json
{
  "refresh_token": "string (>=10)"
}
```

**POST /api/v1/auth/logout**
- Body (JSON):
```json
{
  "refresh_token": "string (>=10)"
}
```

**System (Public)**

**GET /health**
- Body: none

**GET /metrics**
- Body: none
- Response: Prometheus plaintext metrics

**Conversations (JWT Required)**

**GET /api/v1/conversations**
- Query: `cursor` (uuid, optional), `limit` (int, optional, max 100)

**POST /api/v1/conversations**
- Body (JSON):
```json
{
  "title": "string (1-255) | null",
  "model": "string (1-100) | null",
  "system_prompt": "string (1-4000) | null"
}
```

**GET /api/v1/conversations/{id}**
- Body: none

**PATCH /api/v1/conversations/{id}**
- Body (JSON) (at least one field required):
```json
{
  "title": "string (1-255) | null",
  "model": "string (1-100) | null",
  "system_prompt": "string (1-4000) | null",
  "is_archived": true
}
```

**DELETE /api/v1/conversations/{id}**
- Body: none

**Messages (JWT Required)**

**GET /api/v1/conversations/{id}/messages**
- Query: `cursor` (uuid, optional), `limit` (int, optional, max 100)

**POST /api/v1/conversations/{id}/messages**
- Body (JSON):
```json
{
  "content": "string (1-4000)"
}
```
- Response: `text/event-stream` (SSE) with `message.created` and `done`

**POST /api/v1/messages**
- Body (JSON):
```json
{
  "conversation_id": "uuid",
  "content": "string (1-4000)"
}
```
- Response: `text/event-stream` (SSE) with `message.created` and `done`

**Friends (JWT Required)**

**GET /api/v1/friends**
- Query: `limit` (int, optional, default 20, max 100), `skip` (int, optional, default 0)

**DELETE /api/v1/friends/{id}**
- Body: none

**POST /api/v1/friends/search**
- Body (JSON):
```json
{
  "email": "user@example.com"
}
```

**GET /api/v1/friends/requests**
- Body: none

**POST /api/v1/friends/requests**
- Body (JSON):
```json
{
  "id": "uuid"
}
```

**POST /api/v1/friends/requests/accept**
- Body (JSON):
```json
{
  "id": "uuid"
}
```

**POST /api/v1/friends/block**
- Body (JSON):
```json
{
  "id": "uuid"
}
```

**WebSocket (JWT Required)**

**WS /api/v1/ws/{conv_id}**
- Header: `Authorization: Bearer <JWT>`
- Bi-directional streaming (text/binary)

**Error Format**
- All errors are returned as JSON in `ApiResponse` wrapper.
