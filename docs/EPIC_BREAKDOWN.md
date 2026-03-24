# EPIC-01: Authentication

**Goal**: Users can securely register and authenticate with JWT access and refresh tokens
**Success Metric**: 99.9% auth success, refresh flow works end to end
**Priority**: P0 | Effort: M

## STORY-01-01: JWT Login Flow

**As a** user **I want** to login and receive a JWT **so that** I can call protected APIs

### Acceptance Criteria
- GIVEN valid credentials WHEN POST /api/v1/auth/login THEN access token is returned
- GIVEN invalid credentials WHEN POST /api/v1/auth/login THEN 401 with ApiResponse error

### Definition of Done
- [ ] Code written + reviewed
- [ ] Unit tests passing (80%+ coverage)
- [ ] Integration tests passing
- [ ] Deployed to staging
- [ ] QA sign-off
- [ ] Docs updated

**Story Points**: 3 | **Owner**: backend-lead + frontend-lead

---

# EPIC-02: Conversations

**Goal**: Users can create and manage conversations
**Success Metric**: CRUD endpoints functional with proper auth and pagination
**Priority**: P0 | Effort: M

## STORY-02-01: Create Conversation

**As a** user **I want** to create a conversation **so that** I can start chatting

### Acceptance Criteria
- GIVEN valid JWT WHEN POST /api/v1/conversations THEN conversation is created
- GIVEN missing JWT WHEN POST /api/v1/conversations THEN 401 with ApiResponse error

### Definition of Done
- [ ] Code written + reviewed
- [ ] Unit tests passing (80%+ coverage)
- [ ] Integration tests passing
- [ ] Deployed to staging
- [ ] QA sign-off
- [ ] Docs updated

**Story Points**: 3 | **Owner**: backend-lead + frontend-lead

---

# EPIC-03: Real-Time Messages

**Goal**: Users can send messages and receive SSE events
**Success Metric**: SSE stream returns message.created and done events reliably
**Priority**: P0 | Effort: M

## STORY-03-01: Send Message with SSE

**As a** user **I want** to send a message and receive streaming events **so that** I can see real-time updates

### Acceptance Criteria
- GIVEN valid JWT WHEN POST /api/v1/conversations/{id}/messages THEN SSE emits message.created then done
- GIVEN missing/invalid JWT WHEN POST /api/v1/conversations/{id}/messages THEN 401 with ApiResponse error
- GIVEN conversation not owned WHEN POST /api/v1/conversations/{id}/messages THEN 404 with ApiResponse error
- GIVEN Redis unavailable WHEN POST /api/v1/conversations/{id}/messages THEN request succeeds and logs warning

### Definition of Done
- [ ] Code written + reviewed
- [ ] Unit tests passing (80%+ coverage)
- [ ] Integration tests passing
- [ ] Deployed to staging
- [ ] QA sign-off
- [ ] Docs updated

**Story Points**: 5 | **Owner**: backend-lead + frontend-lead
