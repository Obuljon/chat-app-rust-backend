# 🚀 VS Code Copilot — AI Team Orchestrator

Bu papka **VS Code GitHub Copilot** uchun maxsus sozlangan AI agentlar jamoasi hisoblanadi.

> Dastlab Claude Code / Cursor uchun yaratilgan, endi **GitHub Copilot Chat** ga moslashtirildi.  
> Istalgan model ishlatilishi mumkin: Claude 4, GPT-4o, Gemini 2.5 Pro, Grok, DeepSeek R1 va boshqalar.

---

## 📁 Fayl tuzilishi

```
.github/
├── copilot-instructions.md          ← Global instructions (har doim yuklanaadi)
└── prompts/
    ├── project-manager.prompt.md                  ← 📋 PM agent
    ├── rust-actix-web-ackend-lead.prompt.md       ← ⚙️ rust(actix-web) agent
    ├── frontend-lead.prompt.md                    ← 🎨 Next.js frontend agent
    ├── qa-engineer.prompt.md                      ← 🧪 QA/testing agent
    └── team-kickoff.prompt.md                     ← 🚀 Full team activation
```

---

---

## 🎯 Qanday ishlatish

### 1. Loyihangiz root papkasiga ko‘chirish

```bash
cp -r .github/ /path/to/your-project/.github/
```

### 2. VS Code Copilot Chat da agentlarni chaqiring

VS Code Copilot Chat (`Cmd+Shift+I` yoki `Ctrl+Shift+I`) ni oching va:

```
# Bitta agentni ishlatish
#rust-actix-backend-lead     users moduli + JWT + RBAC yarat
#nestjs-backend-lead         orders service + Prisma / Drizzle integratsiyasi
#frontend-lead               dashboard sahifasi + shadcn table + TanStack Query
#qa-engineer                 users CRUD uchun vitest + supertest testlar yoz

# Butun jamoani bir vaqtda ishga tushirish
#team-kickoff
```

### 3. Model tanlash

Copilot Chat da istalgan modelni tanlashingiz mumkin:

Claude 4 Opus / Claude 4 Sonnet → murakkab arxitektura va refactoring
GPT-4o / o1-preview → umumiy kod yozish, muvozanatli
Gemini 2.5 Pro / Gemini 2.0 Flash → tez javob va katta kontekst
DeepSeek R1 / Grok 3 → Rust va backend uchun kuchli

---

## 🏗️ Agent Jamoasi

| Agent                      | Fayl                                    | Asosiy vazifasi & texnologiyalar                              |
| -------------------------- | --------------------------------------- | ------------------------------------------------------------- |
| 📋 Project Manager         | `project-manager.prompt.md`             | Talab → PRD, epic, task breakdown, texnologiya tanlovi        |
| ⚙️ Backend Lead            | `backend-lead.prompt.md`                | NestJS, TypeScript, Prisma/Drizzle/Mongoose, JWT, RBAC, Redis |
| 🦀 Rust Actix Backend Lead | `rust-actix-web-backend-lead.prompt.md` | Rust, Actix-web 4, sqlx, utoipa, high-performance endpointlar |
| 🎨 Frontend Lead           | `frontend-lead.prompt.md`               | Next.js 15 + React Query + shadcn                             |
| 🧪 QA Engineer             | `qa-engineer.prompt.md`                 | Tests across all stacks                                       |
| 🚀 Team Kickoff            | `team-kickoff.prompt.md`                | Full team orchestration                                       |

---

## 🔄 Claude Code vs VS Code Copilot — Farqlari

| Xususiyat       | Claude Code                               | VS Code Copilot                                  |
| --------------- | ----------------------------------------- | ------------------------------------------------ |
| Agent fayllari  | `.claude/agents/*.md`                     | `.github/prompts/*.prompt.md`                    |
| Global config   | `CLAUDE.md` yoki `CLAUDE.mdx`             | `.github/copilot-instructions.md`                |
| Agent chaqirish | `"Use rust-actix-web-backend-lead to..."` | `#rust-actix-backend-lead ...`                   |
| Model tanlash   | faqat Claude                              | Claude, GPT, Gemini, Grok, DeepSeek va boshqalar |
| Frontmatter     | `name`, `model`, `tools`                  | `mode: agent, description, tools `               |

---

## ⚡ Pro Tips

1. **Agent mode** — Copilot Chat da "Agent" mode ni tanlang (Ask emas)
2. **Multi-file edit** — Agentlar fayllarni yaratishi va tahrirlashi mumkin
3. **Terminal** — Terminal buyruqlarini ishlatishga ruxsat bering (masalan cargo add, npm install)
4. **Context** — `#file:path/to/file`|| `#file:path/**/*.md`  bilan qo'shimcha context bering

---

## 📋 Workflow Misol

```# 1. Loyiha rejalashtirish
#project-manager     Ushbu talabni o‘qi va PRD + API contract yarating: [talab matnini yozing]

# 2. Backend (NestJS varianti)
#nestjs-backend-lead docs/prd.md va docs/api-contract.yaml ga qarab users moduli + JWT + RBAC qur

# 2. alt. Backend (Rust varianti — yuqori yuklama uchun)
#rust-actix-backend-lead docs/prd.md va docs/api-contract.yaml ga qarab users moduli + JWT + RBAC qur

# analytics endpoint (high throughput) + sqlx + redis cache qur

# 3. Frontend
#frontend-lead       API contract ga qarab dashboard + shadcn/ui table + TanStack Query bilan sahifa yarating

# 4. Testlar
#qa-engineer         users CRUD uchun vitest + supertest + integration testlar yoz

# Yoki hammasini bir vaqtda ishga tushirish
#team-kickoff        Yangi "Order Management" modulini to‘liq qurish (backend + frontend + test)
```
