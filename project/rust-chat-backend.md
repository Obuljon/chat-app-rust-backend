# Rust (Actix-web) + PostgreSQL — AI Agent Chat Backend
> Senior-darajali arxitektura rejasi

---

## Mundarija

1. [Arxitektura principi](#1-arxitektura-principi)
2. [Loyiha strukturasi](#2-loyiha-strukturasi)
3. [Cargo.toml](#3-cargotoml)
4. [PostgreSQL Schema](#4-postgresql-schema)
5. [Error handling](#5-error-handling)
6. [AI Agent — Tool use loop](#6-ai-agent--tool-use-loop)
7. [API Endpointlar](#7-api-endpointlar)
8. [Security checklist](#8-security-checklist)
9. [Testing strategiyasi](#9-testing-strategiyasi)
10. [Docker — Multi-stage build](#10-docker--multi-stage-build)
11. [Rivojlanish bosqichlari](#11-rivojlanish-bosqichlari)

---

## 1. Arxitektura Principi

**Hexagonal Architecture (Ports & Adapters)**

```
┌─────────────────────────────────────────────────────┐
│                    Client (HTTP / WS)                │
└──────────────────────────┬──────────────────────────┘
                           │
┌──────────────────────────▼──────────────────────────┐
│              API Layer  (actix-web handlers)         │
│          Middleware: JWT · Rate limit · Tracing      │
└──────────────────────────┬──────────────────────────┘
                           │
┌──────────────────────────▼──────────────────────────┐
│               Domain Layer  (pure Rust)              │
│        Use cases · Entities · Ports (Traits)         │
└────────────┬──────────────────────────┬─────────────┘
             │                          │
┌────────────▼──────────┐  ┌───────────▼─────────────┐
│  Infrastructure: DB   │  │  Infrastructure: LLM     │
│  sqlx + PostgreSQL    │  │  Anthropic streaming     │
│  Redis (cache/limit)  │  │  Tool registry           │
└───────────────────────┘  └─────────────────────────┘
```

**Asosiy qoidalar:**
- `domain/` — hech qanday infra crate import qilmaydi
- `infrastructure/` — faqat `domain/ports/` traitlarini implement qiladi
- `api/` — faqat use caseslarni chaqiradi, biznes logikasi yo'q
- Har bir layer uchun alohida `Error` type (`thiserror`)

---

## 2. Loyiha Strukturasi

```
ai-chat-backend/
├── Cargo.toml
├── Cargo.lock
├── .env.example
├── docker-compose.yml
├── Dockerfile
│
├── .github/
│   └── workflows/
│       ├── ci.yml           # test + clippy + fmt
│       └── deploy.yml       # main branch → VPS
│
├── migrations/              # sqlx migrate
│   ├── 20240101_users.sql
│   ├── 20240102_conversations.sql
│   ├── 20240103_messages.sql
│   ├── 20240104_tool_calls.sql
│   └── 20240105_refresh_tokens.sql
│
├── config/
│   ├── base.toml
│   ├── development.toml
│   └── production.toml
│
└── src/
    ├── main.rs              # Entrypoint, server bootstrap
    ├── lib.rs               # Re-exports, app builder
    │
    ├── config/
    │   └── mod.rs           # Config deserialization (config crate)
    │
    ├── domain/              # Core business logic — NO infra deps
    │   ├── mod.rs
    │   ├── error.rs         # AppError enum
    │   ├── entities/
    │   │   ├── user.rs
    │   │   ├── conversation.rs
    │   │   └── message.rs
    │   ├── ports/           # Trait abstractions (interfaces)
    │   │   ├── user_repo.rs
    │   │   ├── conversation_repo.rs
    │   │   ├── message_repo.rs
    │   │   └── llm_client.rs
    │   └── use_cases/
    │       ├── auth.rs
    │       ├── chat.rs
    │       └── agent.rs
    │
    ├── infrastructure/      # Port implementations
    │   ├── db/
    │   │   ├── mod.rs
    │   │   ├── pool.rs      # PgPool setup, pgbouncer config
    │   │   ├── user_repo.rs
    │   │   ├── conversation_repo.rs
    │   │   └── message_repo.rs
    │   ├── cache/
    │   │   └── redis.rs     # Session, rate-limit store
    │   └── llm/
    │       ├── mod.rs
    │       ├── anthropic.rs # Streaming SSE client
    │       └── tools/
    │           ├── mod.rs
    │           ├── registry.rs
    │           ├── web_search.rs
    │           └── calculator.rs
    │
    ├── api/                 # HTTP handlers (thin layer)
    │   ├── mod.rs
    │   ├── routes.rs
    │   ├── handlers/
    │   │   ├── auth.rs
    │   │   ├── conversations.rs
    │   │   └── messages.rs
    │   ├── ws/
    │   │   ├── mod.rs
    │   │   └── session.rs   # Actix WebSocket actor
    │   ├── middleware/
    │   │   ├── auth.rs      # JWT extractor
    │   │   ├── rate_limit.rs
    │   │   └── request_id.rs
    │   └── dto/             # Request/Response types
    │       ├── auth.rs
    │       ├── conversation.rs
    │       └── message.rs
    │
    └── telemetry/
        └── mod.rs           # OpenTelemetry + tracing-subscriber
```

---

## 3. Cargo.toml

```toml
[package]
name    = "ai-chat-backend"
version = "0.1.0"
edition = "2021"

[profile.release]
opt-level     = 3
lto           = true
codegen-units = 1
strip         = true

[dependencies]
# Web
actix-web        = { version = "4", features = ["rustls"] }
actix-ws         = "0.3"
actix-web-actors = "4"

# Async runtime
tokio        = { version = "1", features = ["full"] }
futures      = "0.3"
tokio-stream = "0.1"

# Database
sqlx = { version = "0.7", features = [
  "runtime-tokio-rustls", "postgres",
  "uuid", "chrono", "macros", "migrate"
] }

# Redis
deadpool-redis = "0.14"

# Serialization
serde      = { version = "1", features = ["derive"] }
serde_json = "1"

# Auth
jsonwebtoken = "9"
argon2       = "0.5"   # Argon2id password hashing
uuid         = { version = "1", features = ["v4", "serde"] }

# Config
config  = "0.14"
dotenvy = "0.15"

# HTTP client (LLM streaming)
reqwest = { version = "0.11", features = ["json", "stream", "rustls-tls"] }

# Error handling
thiserror = "1"
anyhow    = "1"

# Validation
validator = { version = "0.16", features = ["derive"] }

# Time
chrono = { version = "0.4", features = ["serde"] }

# Observability
tracing              = "0.1"
tracing-subscriber   = { version = "0.3", features = ["env-filter", "json"] }
tracing-actix-web    = "0.7"
opentelemetry        = "0.21"
opentelemetry-otlp   = "0.14"
opentelemetry_sdk    = "0.21"
prometheus           = "0.13"
actix-web-prom       = "0.7"

[dev-dependencies]
actix-test = "0.1"
wiremock   = "0.5"    # Mock LLM API in tests
sqlx       = { version = "0.7", features = ["test"] }
fake       = "2.9"
rstest     = "0.18"
```

---

## 4. PostgreSQL Schema

```sql
-- ─── EXTENSIONS ──────────────────────────────────────────────
CREATE EXTENSION IF NOT EXISTS "pgcrypto";
CREATE EXTENSION IF NOT EXISTS "pg_trgm";  -- full-text search

-- ─── USERS ───────────────────────────────────────────────────
CREATE TABLE users (
    id            UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    username      VARCHAR(50)  UNIQUE NOT NULL,
    email         VARCHAR(255) UNIQUE NOT NULL,
    password_hash TEXT         NOT NULL,   -- Argon2id
    is_active     BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_users_email    ON users(email);
CREATE INDEX idx_users_username ON users(username);

-- ─── REFRESH TOKENS ──────────────────────────────────────────
CREATE TABLE refresh_tokens (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash TEXT        NOT NULL UNIQUE,  -- sha256(raw_token)
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    user_agent TEXT,
    ip_address INET,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_rt_user_id ON refresh_tokens(user_id);

-- ─── SOCIAL / FRIENDS ────────────────────────────────────────
CREATE TABLE friend_requests (
    id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    requester_id UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    recipient_id UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT friend_requests_unique_pair UNIQUE (requester_id, recipient_id),
    CONSTRAINT friend_requests_not_self CHECK (requester_id <> recipient_id)
);
CREATE INDEX idx_friend_requests_requester_id ON friend_requests(requester_id);
CREATE INDEX idx_friend_requests_recipient_id ON friend_requests(recipient_id);

CREATE TABLE friendships (
    id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_low_id  UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    user_high_id UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT friendships_unique_pair UNIQUE (user_low_id, user_high_id),
    CONSTRAINT friendships_not_self CHECK (user_low_id <> user_high_id)
);
CREATE INDEX idx_friendships_user_low_id ON friendships(user_low_id);
CREATE INDEX idx_friendships_user_high_id ON friendships(user_high_id);

CREATE TABLE friend_chats (
    id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_low_id  UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    user_high_id UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT friend_chats_unique_pair UNIQUE (user_low_id, user_high_id),
    CONSTRAINT friend_chats_not_self CHECK (user_low_id <> user_high_id)
);
CREATE INDEX idx_friend_chats_user_low_id ON friend_chats(user_low_id);
CREATE INDEX idx_friend_chats_user_high_id ON friend_chats(user_high_id);

CREATE TABLE user_blocks (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    blocker_id UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    blocked_id UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT user_blocks_unique_pair UNIQUE (blocker_id, blocked_id),
    CONSTRAINT user_blocks_not_self CHECK (blocker_id <> blocked_id)
);
CREATE INDEX idx_user_blocks_blocker_id ON user_blocks(blocker_id);
CREATE INDEX idx_user_blocks_blocked_id ON user_blocks(blocked_id);

-- ─── CONVERSATIONS ────────────────────────────────────────────
CREATE TABLE conversations (
    id            UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id       UUID         NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title         VARCHAR(255),
    model         VARCHAR(100) NOT NULL DEFAULT 'claude-sonnet-4-20250514',
    system_prompt TEXT,
    is_archived   BOOLEAN      NOT NULL DEFAULT FALSE,
    created_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_conv_user_id     ON conversations(user_id, updated_at DESC);
CREATE INDEX idx_conv_user_active ON conversations(user_id) WHERE NOT is_archived;

-- ─── MESSAGES ─────────────────────────────────────────────────
CREATE TABLE messages (
    id              UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    conversation_id UUID        NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    role            VARCHAR(20) NOT NULL
                        CHECK (role IN ('user','assistant','tool','system')),
    content         TEXT        NOT NULL,
    input_tokens    INT,
    output_tokens   INT,
    latency_ms      INT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_msg_conv_id ON messages(conversation_id, created_at ASC);

-- ─── TOOL CALLS ───────────────────────────────────────────────
CREATE TABLE tool_calls (
    id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    message_id  UUID         NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    tool_name   VARCHAR(100) NOT NULL,
    input       JSONB        NOT NULL DEFAULT '{}',
    output      JSONB,
    status      VARCHAR(20)  NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','success','error')),
    duration_ms INT,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_tc_message_id ON tool_calls(message_id);

-- ─── AUTO updated_at TRIGGER ──────────────────────────────────
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN NEW.updated_at = NOW(); RETURN NEW; END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_users_updated_at
    BEFORE UPDATE ON users FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_conv_updated_at
    BEFORE UPDATE ON conversations FOR EACH ROW EXECUTE FUNCTION set_updated_at();
```

### Social Router DB Summary

Production serverga o'rnatishda friend routerlar uchun quyidagi jadvallar bo'lishi shart:

- `friend_requests`
  - `POST /api/v1/friends/requests` uchun yoziladi
  - `POST /api/v1/friends/requests/accept` va `DELETE /api/v1/friends/{id}` da tozalanadi

- `friendships`
  - `POST /api/v1/friends/requests/accept` da yaratiladi
  - `GET /api/v1/friends` shu jadvaldan list oladi
  - `POST /api/v1/friends/block` va `DELETE /api/v1/friends/{id}` da o'chiriladi

- `friend_chats`
  - do'stlik qabul qilinganda pair-based social chat bog'lanishini saqlaydi
  - `POST /api/v1/friends/block` va `DELETE /api/v1/friends/{id}` da o'chiriladi

- `user_blocks`
  - `POST /api/v1/friends/block` da yoziladi
  - `DELETE /api/v1/friends/{id}` bo'lganda saqlanib qoladi

Deploy eslatma:

- Agar production DB user'ida `CREATE TABLE` huquqi bo'lmasa, yuqoridagi SQL'ni deploydan oldin manual ishga tushiring.
- Agar backend startup paytida schema yaratishini istasangiz, servis ishlatayotgan DB user'ida DDL ruxsatlari bo'lishi kerak.

---

## 5. Error Handling

```rust
// src/domain/error.rs

use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Rate limit exceeded")]
    RateLimited,

    #[error("LLM service error: {0}")]
    LlmError(String),

    #[error("Database error")]
    Database(#[from] sqlx::Error),

    #[error("Internal error")]
    Internal(#[from] anyhow::Error),
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::NotFound(_)     => StatusCode::NOT_FOUND,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Validation(_)   => StatusCode::UNPROCESSABLE_ENTITY,
            Self::RateLimited     => StatusCode::TOO_MANY_REQUESTS,
            Self::LlmError(_)     => StatusCode::BAD_GATEWAY,
            _                     => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).json(json!({
            "error": {
                "code":    self.error_code(),
                "message": self.to_string(),
            }
        }))
    }
}
```

---

## 6. AI Agent — Tool Use Loop

```rust
// src/domain/use_cases/agent.rs

const MAX_TOOL_ITERATIONS: usize = 10;
const MAX_CONTEXT_TOKENS:  usize = 80_000;

pub struct AgentRunner {
    llm:   Arc<dyn LlmClient>,
    tools: Arc<ToolRegistry>,
    repo:  Arc<dyn MessageRepo>,
}

impl AgentRunner {
    /// Streaming agent loop — yields events to WebSocket actor
    pub async fn run(
        &self,
        conv_id:  Uuid,
        user_msg: &str,
        tx:       mpsc::Sender<AgentEvent>,
    ) -> Result<(), AppError> {
        // 1. Tarixni yuklash + context window boshqarish
        let mut history = self.repo
            .load_recent(conv_id, MAX_CONTEXT_TOKENS)
            .await?;

        history.push(Message::user(user_msg));

        // 2. Agentic tool-use loop
        for _iteration in 0..MAX_TOOL_ITERATIONS {
            let response = self.llm
                .complete_with_tools(&history, self.tools.schemas())
                .await
                .map_err(|e| AppError::LlmError(e.to_string()))?;

            match response {
                // Yakuniy javob
                LlmResponse::Text { content, usage } => {
                    let msg = self.repo
                        .save(conv_id, Role::Assistant, &content, usage)
                        .await?;
                    tx.send(AgentEvent::FinalMessage(msg)).await.ok();
                    return Ok(());
                }

                // Tool chaqiruvlari — parallel bajariladi
                LlmResponse::ToolUse { calls } => {
                    tx.send(AgentEvent::ToolsStarted(calls.len())).await.ok();

                    let results = futures::future::join_all(
                        calls.iter().map(|c| self.tools.execute(c))
                    ).await;

                    for (call, result) in calls.iter().zip(results) {
                        let result = result?;
                        history.push(Message::tool_result(call, &result));
                        self.repo.save_tool_call(call, &result).await?;
                    }
                    // Loop davom etadi
                }

                // Oraliq stream chunk
                LlmResponse::StreamChunk(chunk) => {
                    tx.send(AgentEvent::StreamChunk(chunk)).await.ok();
                }
            }
        }

        Err(AppError::LlmError("Max iterations reached".into()))
    }
}
```

**Tool Registry:**

```rust
// src/infrastructure/llm/tools/registry.rs

pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        let mut registry = Self { tools: HashMap::new() };
        registry.register(WebSearchTool::new());
        registry.register(CalculatorTool::new());
        // registry.register(CodeRunnerTool::new());
        registry
    }

    pub fn schemas(&self) -> Vec<ToolSchema> {
        self.tools.values().map(|t| t.schema()).collect()
    }

    pub async fn execute(&self, call: &ToolCall) -> Result<ToolResult, AppError> {
        let tool = self.tools.get(&call.name)
            .ok_or_else(|| AppError::NotFound(format!("Tool '{}' not found", call.name)))?;

        let span = tracing::info_span!("tool_call", tool = %call.name);
        tool.execute(&call.input).instrument(span).await
    }
}
```

---

## 7. API Endpointlar

```
# Auth
POST   /api/v1/auth/register
POST   /api/v1/auth/login
POST   /api/v1/auth/refresh
POST   /api/v1/auth/logout

# Friends
POST /api/v1/friends/search
POST /api/v1/friends/requests
POST /api/v1/friends/requests/accept
GET /api/v1/friends?limit=<int>&skip=<int>
POST /api/v1/friends/block
DELETE /api/v1/friends/{id}

# Conversations
GET    /api/v1/conversations              # cursor-based pagination
POST   /api/v1/conversations
GET    /api/v1/conversations/:id
PATCH  /api/v1/conversations/:id
DELETE /api/v1/conversations/:id

# Messages
GET    /api/v1/conversations/:id/messages # cursor pagination
POST   /api/v1/conversations/:id/messages # send + HTTP SSE stream

# WebSocket
WS     /api/v1/ws/:conv_id               # bi-directional streaming

# System
GET    /health
GET    /metrics                           # Prometheus scrape
```

**Routes konfiguratsiyasi:**

```rust
// src/api/routes.rs

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1")
            .service(
                web::scope("/auth")
                    .wrap(RateLimiter::new(5, Duration::from_secs(60)))  // 5 req/min
                    .route("/register", web::post().to(auth::register))
                    .route("/login",    web::post().to(auth::login))
                    .route("/refresh",  web::post().to(auth::refresh))
                    .route("/logout",   web::post().to(auth::logout)),
            )
            .service(
                web::scope("/conversations")
                    .wrap(JwtAuth::new())
                    .wrap(RateLimiter::new(60, Duration::from_secs(60)))
                    .route("",           web::get().to(conversations::list))
                    .route("",           web::post().to(conversations::create))
                    .route("/{id}",      web::get().to(conversations::get))
                    .route("/{id}",      web::patch().to(conversations::update))
                    .route("/{id}",      web::delete().to(conversations::delete))
                    .route("/{id}/messages", web::get().to(messages::list))
                    .route("/{id}/messages", web::post().to(messages::send)),
            )
            .route("/ws/{conv_id}", web::get().to(ws::upgrade)),
    );
}
```

---

## 8. Security Checklist

| Soha | Yondashuv |
|------|-----------|
| **Parol** | Argon2id — `m=65536, t=3, p=4` |
| **JWT** | Access token: 15 daqiqa · Refresh token: 7 kun (DB da hash saqlanadi) |
| **Token rotation** | Har refresh da yangi token, eskisi revoke |
| **Rate limiting** | Redis token bucket — auth endpointlar: 5/min, boshqalar: 60/min |
| **Input validation** | `validator` crate — har DTO da `#[validate]` macro |
| **SQL injection** | `sqlx` query macros — compile-time parametrize |
| **Secrets** | Dev: `.env` · Prod: HashiCorp Vault yoki env inject |
| **CORS** | Faqat whitelist domenlar |
| **HTTP headers** | `X-Request-ID`, `Strict-Transport-Security`, `X-Content-Type-Options` |
| **WS auth** | Upgrade so'rovida `Authorization: Bearer <token>` tekshiriladi |

---

## 9. Testing Strategiyasi

```
tests/
├── unit/
│   ├── domain/
│   │   ├── agent_loop_test.rs       # Mock LlmClient bilan
│   │   └── use_cases_test.rs
│   └── api/
│       └── dto_validation_test.rs
│
├── integration/
│   ├── auth_flow_test.rs            # Real DB (sqlx::test)
│   ├── conversation_test.rs
│   └── ws_stream_test.rs            # actix-test + tokio
│
└── e2e/
    └── full_agent_cycle_test.rs     # wiremock LLM, real DB
```

**sqlx::test — avtomatik test DB:**

```rust
#[sqlx::test(migrations = "./migrations")]
async fn test_create_conversation(pool: PgPool) {
    let repo = PgConversationRepo::new(pool);
    let user = factory::create_user(&repo).await;

    let conv = repo
        .create(user.id, Some("Test conversation"))
        .await
        .unwrap();

    assert_eq!(conv.title.as_deref(), Some("Test conversation"));
    assert_eq!(conv.user_id, user.id);
    assert!(!conv.is_archived);
}
```

**LLM mock wiremock bilan:**

```rust
#[tokio::test]
async fn test_agent_tool_loop() {
    let mock_server = MockServer::start().await;

    // Birinchi call: tool use
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(tool_use_response()))
        .up_to_n_times(1)
        .mount(&mock_server)
        .await;

    // Ikkinchi call: final text
    Mock::given(method("POST"))
        .and(path("/v1/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(text_response("Done!")))
        .mount(&mock_server)
        .await;

    let agent = build_agent_with_base_url(mock_server.uri());
    let result = agent.run(conv_id, "Search for Rust", tx).await;

    assert!(result.is_ok());
}
```

**Cargo commands:**

```bash
cargo test                        # Barcha testlar
cargo test --test e2e_*           # Faqat E2E
cargo llvm-cov --html             # Coverage report
cargo bench                       # Criterion benchmarks
cargo clippy -- -D warnings       # Lint (CI da mandatory)
cargo fmt --check                 # Format check (CI da mandatory)
```

---

## 10. Docker — Multi-stage Build

```dockerfile
# ─── Stage 1: Builder ──────────────────────────────────────────
FROM rust:1.78-slim AS builder
WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config libssl-dev && \
    rm -rf /var/lib/apt/lists/*

# Dependency caching layer (source o'zgarmasa rebuild bo'lmaydi)
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main(){}" > src/main.rs
RUN cargo build --release
RUN rm src/main.rs

# Asosiy source
COPY src ./src
COPY migrations ./migrations
RUN touch src/main.rs && cargo build --release

# ─── Stage 2: Runtime (minimal) ────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates libssl3 && \
    rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/ai-chat-backend /usr/local/bin/
COPY --from=builder /app/migrations /migrations

# Non-root user
RUN useradd -r -s /bin/false appuser
USER appuser

EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s \
  CMD curl -f http://localhost:8080/health || exit 1

CMD ["ai-chat-backend"]
```

**docker-compose.yml (development):**

```yaml
version: "3.9"

services:
  app:
    build: .
    ports:
      - "8080:8080"
    environment:
      - DATABASE_URL=postgres://chat:secret@postgres:5432/chatdb
      - REDIS_URL=redis://redis:6379
      - ANTHROPIC_API_KEY=${ANTHROPIC_API_KEY}
      - JWT_SECRET=${JWT_SECRET}
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy

  postgres:
    image: postgres:16-alpine
    environment:
      POSTGRES_USER: chat
      POSTGRES_PASSWORD: secret
      POSTGRES_DB: chatdb
    volumes:
      - pg_data:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U chat"]
      interval: 5s
      timeout: 3s
      retries: 5

  redis:
    image: redis:7-alpine
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 5s

volumes:
  pg_data:
```

---

## 11. Rivojlanish Bosqichlari

| Sprint | Hafta | Maqsad |
|--------|-------|--------|
| **Sprint 1** | 1-hafta | Infra setup: DB schema, migrations, CI pipeline, config system |
| **Sprint 2** | 1-hafta | Auth: register/login, JWT access + refresh token rotation |
| **Sprint 3** | 1-hafta | Conversation + message CRUD, cursor-based pagination |
| **Sprint 4** | 1-hafta | LLM integratsiya: sodda HTTP SSE streaming |
| **Sprint 5** | 1-hafta | WebSocket actor, bi-directional streaming |
| **Sprint 6** | 1-hafta | AI Agent: tool-use loop, tool registry, context management |
| **Sprint 7** | 1-hafta | Observability: OpenTelemetry, Prometheus, structured JSON logs |
| **Sprint 8** | 1-hafta | Security hardening: Argon2id, rate limiting, header policies |
| **Sprint 9** | 1-hafta | Load testing (k6), performance tuning, connection pooling |
| **Sprint 10** | 1-hafta | Production deploy: Docker, VPS, Nginx, monitoring dashboards |

---

## .env.example

```env
# Server
SERVER_HOST=127.0.0.1
SERVER_PORT=8080

# Database
DATABASE_URL=postgres://chat:secret@localhost:5432/chatdb
DATABASE_MAX_CONNECTIONS=20
DATABASE_MIN_CONNECTIONS=2

# Redis
REDIS_URL=redis://localhost:6379

# Auth
JWT_SECRET=your-super-secret-key-min-32-chars
JWT_ACCESS_TTL_MINUTES=15
JWT_REFRESH_TTL_DAYS=7

# LLM
ANTHROPIC_API_KEY=sk-ant-...
LLM_MODEL=claude-sonnet-4-20250514
LLM_MAX_TOKENS=4096
AGENT_MAX_ITERATIONS=10

# Observability
RUST_LOG=info,ai_chat_backend=debug
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
```

---

*Tayyorlagan: Senior Backend Engineer · Rust + PostgreSQL AI Chat Architecture*

---

## 12. Current Task Note — 2026-03-27

Quyidagi social friend API o'zgarishlari implement qilinadi:

- `POST /api/v1/friends/search`
  - Body: `{ "email": "user@example.com" }`
  - Maqsad: email orqali foydalanuvchini topish va relationship status qaytarish.

- `POST /api/v1/friends/requests`
  - Body: `{ "id": "<target-user-uuid>" }`
  - Maqsad: foydalanuvchiga do'stlik taklifi yuborish.

- `POST /api/v1/friends/requests/accept`
  - Body: `{ "id": "<requester-user-uuid>" }`
  - Maqsad: kiruvchi do'stlik so'rovini qabul qilish.
  - DB: `friendships` jadvaliga 2 ta friend id saqlanadi.

- `GET /api/v1/friends?limit=<int>&skip=<int>`
  - Maqsad: do'stlar ro'yxatini pagination bilan qaytarish.
  - `limit` va `skip` query orqali olinadi.

- `POST /api/v1/friends/block`
  - Body: `{ "id": "<blocked-user-uuid>" }`
  - Maqsad: foydalanuvchini block qilish.
  - DB: `user_blocks` jadvalida kim kimni block qilgani saqlanadi.

- `DELETE /api/v1/friends/{id}`
  - Maqsad: do'stlar orasidagi bog'lanishni olib tashlash.
  - DB cleanup:
    - `friend_requests` yozuvlari o'chiriladi
    - `friendships` yozuvi o'chiriladi
    - `user_blocks` yozuvlari saqlanib qoladi

Texnik eslatma:

- Loyiha ichida `friendships` va `user_blocks` jadvallari allaqachon mavjud bo'lsa, ular qayta ishlatiladi.
- Hozirgi `conversations` modeli foydalanuvchi-AI chat oqimi sifatida yozilgan. Shuning uchun ushbu task doirasida `DELETE` amali relationship bilan bog'liq social jadvallarni tozalashga fokuslanadi; pair-based friend chat uchun alohida bog'lovchi schema keyinroq kerak bo'lishi mumkin.
