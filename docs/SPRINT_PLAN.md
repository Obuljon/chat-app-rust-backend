# Sprint Plan — AI Chat Backend

## Sprint 1 (Week 1): Infra Setup
**Goal**: DB schema, migrations, CI pipeline, config system
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| DB schema + migrations | backend-lead | 3 | P0 |
| Config system + .env.example | backend-lead | 2 | P0 |
| CI: fmt/clippy/test | backend-lead | 2 | P0 |

## Sprint 2 (Week 2): Authentication
**Goal**: Users can register/login with JWT access + refresh rotation
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| Auth endpoints + JWT middleware | backend-lead | 5 | P0 |
| Refresh token rotation | backend-lead | 3 | P0 |

## Sprint 3 (Week 3): Conversations + Messages
**Goal**: Conversation CRUD + message send and pagination
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| Conversation CRUD | backend-lead | 5 | P0 |
| POST /conversations/{id}/messages + SSE | backend-lead | 5 | P0 |
| Message pagination | backend-lead | 3 | P1 |

## Sprint 4 (Week 4): LLM Integration
**Goal**: SSE streaming from LLM with tool use loop scaffolding
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| LLM HTTP client + streaming | ai-engineer-lead | 5 | P0 |
| Tool registry scaffold | ai-engineer-lead | 3 | P1 |

## Sprint 5 (Week 5): WebSocket Streaming
**Goal**: Bi-directional WS streaming
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| WebSocket actor | backend-lead | 5 | P0 |
| WS auth + rate limits | backend-lead | 3 | P1 |

## Sprint 6 (Week 6): Agent Loop
**Goal**: Tool-use loop + context management
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| Agent loop | ai-engineer-lead | 5 | P0 |
| Context window management | ai-engineer-lead | 3 | P1 |

## Sprint 7 (Week 7): Observability
**Goal**: Tracing, metrics, OTEL
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| Structured logging | backend-lead | 3 | P0 |
| Prometheus metrics | backend-lead | 3 | P1 |

## Sprint 8 (Week 8): Security Hardening
**Goal**: Argon2id, rate limits, headers
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| Rate limiting | backend-lead | 3 | P0 |
| Security headers | backend-lead | 2 | P1 |

## Sprint 9 (Week 9): Load Testing
**Goal**: Performance testing and tuning
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| k6 load tests | backend-lead | 3 | P0 |
| Pool tuning | backend-lead | 2 | P1 |

## Sprint 10 (Week 10): Production Deploy
**Goal**: Docker, VPS deploy, monitoring
| Task | Owner | Points | Priority |
| --- | --- | --- | --- |
| Docker multi-stage build | backend-lead | 2 | P0 |
| Deploy pipeline | backend-lead | 3 | P0 |
