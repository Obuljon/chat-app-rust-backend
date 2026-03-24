# Product Requirements Document — AI Chat Backend

## Problem Statement
Users need a reliable, secure, real-time chat backend for AI conversations. The system must authenticate users, store conversations and messages, and stream responses with low latency.

## Target Users
- Primary: Product teams building AI chat experiences for end users
- Secondary: Internal engineering teams integrating LLM workflows and tools

## Success Metrics
- Message send API p95 < 200ms under 1000 RPS (LLM response excluded)
- 99.9% success rate for POST /api/v1/conversations/{id}/messages
- SSE stream delivers first event within 500 ms of request acceptance

## Scope — MVP

### MUST HAVE (launch blockers)
- JWT authentication and authorization
- Conversation and message storage in PostgreSQL
- POST /api/v1/conversations/{id}/messages with SSE response
- Redis cache of last 50 messages per conversation
- Structured JSON logging with tracing
- Consistent error response format

### SHOULD HAVE (high value)
- Cursor-based pagination for messages
- WebSocket streaming endpoint
- Rate limiting for auth and message endpoints

### WON'T HAVE (v1 exclusions)
- File uploads or rich media messages
- Multi-tenant org management
- Full admin UI or analytics dashboards

## Technical Constraints
- Rust + Actix-web 4.x
- PostgreSQL 16 with sqlx macros
- Redis 7 for cache and rate limits
- JWT auth using jsonwebtoken
- Tracing with structured JSON logs

## Open Questions
| # | Question | Owner | Deadline |
| --- | --- | --- | --- |
| 1 | Max message length beyond 4000 chars? | PM | Sprint 3 |
| 2 | LLM provider contracts (Anthropic vs others)? | AI lead | Sprint 4 |
| 3 | Retention policy for messages and cache TTL? | PM | Sprint 3 |

## Risk Register
| Risk | Probability | Impact | Mitigation | Owner |
| --- | --- | --- | --- | --- |
| Redis outages degrade caching | Medium | Medium | Graceful fallback with logging | backend-lead |
| JWT secret misconfiguration | Medium | High | Startup validation + env checks | backend-lead |
| Schema mismatches for sqlx macros | Medium | Medium | CI with sqlx::test and migrations | backend-lead |
| Scope creep | High | Medium | Strict WON'T HAVE list | PM |
