# 🚀 AI Development Team — VS Code Copilot Edition

Bu loyiha AI agentlar jamoasi tomonidan quriladi.  
Har bir agent `.github/prompts/` papkasida aniqlangan.

## Team

| Agent                 | Specialty                                            | Copilot Command           |
| --------------------- | ---------------------------------------------------- | ------------------------- |
| 📋 project-manager    | Talablar, PRD, task breakdown, arxitektura reja      | `#project-manager`        |
| 🎨 frontend-lead      | Next.js / Vite + React + Tailwind + shadcn/ui        | `#frontend-lead`          |
| ⚙️ nestjs-backend     | NestJS + TypeScript + PostgreSQL / MongoDB / Redis   | `#nestjs-backend`         |
| 🦀 rust-actix-backend | Rust + Actix-web (high-performance / critical parts) | `#rust-actix-backend`     |
| 🧪 qa-engineer        | Unit / integration / e2e testlar                     | `#rust-actix-qa-engineer` |
| 🛠️ devops-lead        | Docker, Nginx, CI/CD (GitHub Actions)                | `#devops-lead`            |
| 🔀 git-flow-lead      | Git flow, conventional commits, release jarayoni     | `#git-flow-lead`          |

## Quick Usage (VS Code Copilot Chat)

# Butun jamoani ishga tushirish

#team-kickoff

# Alohida agentlarga murojaat

#project-manager Ushbu foydalanuvchi talabini PRD ga aylantir
#nestjs-backend users moduli + RBAC + JWT yarat
#rust-actix-backend high-load analytics endpoint (Actix-web)
#frontend-lead dashboard sahifasi + TanStack Router + shadcn table
#rust-actix-web-qa-engineer users CRUD uchun testlar yoz (vitest + supertest)
#devops-lead docker-compose + nginx reverse proxy sozla

## Project Tech Stack

# Frontend

- React 18/19, Next.js 14/15 (App Router), Vite, TypeScript (strict),
- Tailwind CSS 4, shadcn/ui, Zod, TanStack Router / TanStack Query,
- Custom hooks, Chart.js
- Backend
- Node.js 20/22 + NestJS 10/11 (asosiy tanlov)
- Rust 1.80+ + Actix-web 4 (yuqori yuklama / performance-critical qismlar uchun)
- Databases & Cache
- PostgreSQL 16 / MySQL 8 (relational, asosiy)
- MongoDB 7 (document, ba'zi modullar uchun)
- Redis 7 (cache, session, rate-limiting, queue)
- Authentication & Authorization
- JWT (jsonwebtoken / @nestjs/jwt), RBAC
- API Style
- RESTful + ba'zi joylarda NATS messaging (microservices aloqasi)
- Telegram integratsiya
- node-telegram-bot-api / telegraf yoki nestjs-telegraf
- DevOps & Infra
- Docker + docker-compose
- Nginx (reverse proxy, static fayllar)
- GitHub Actions (CI/CD)
- Linux (Ubuntu server)
- Testing
- Vitest + React Testing Library (frontend)
- Jest + supertest (NestJS)
- actix_web::test + testcontainers-rs (Rust)
- Playwright / Cypress (E2E, ixtiyoriy)
- Code Quality
- ESLint + Prettier + TypeScript strict
- cargo clippy + rustfmt (Rust)
- Conventional Commits
- Husky + lint-staged

## Standards & Non-negotiable qoidalar

- TypeScript — strict: true, noImplicitAny, exactOptionalPropertyTypes
- Rust — #![deny(clippy::all)], no unwrap/expect in production code
- Hech qachon any ishlatilmaydi (frontend va backend’da)
- Barcha public API’larga OpenAPI / Swagger hujjati (NestJS → @nestjs/swagger, Rust → utoipa)
- Barcha mutation va muhim query’larga test yozilishi shart
- Maqsadli test coverage: ≥ 75–85% (muhim modullarda 85%+)
- .env fayllar git’ga qo‘shilmaydi → faqat .env.example
- Sensitive ma’lumotlar (token, parol, api key) log’ga chiqarilmaydi
- Rate limiting + CORS + helmet / actix-web middleware’lari majbur

## Agent Orchestration Rules

1.Har bir agent faqat o‘z domenida ishlaydi va boshqa agentlarning kodini o‘zgartirmaydi
2.Backend tanlovi: odatda #nestjs-backend, faqat yuqori performance yoki resurs cheklangan holatlarda #rust-actix-backend
3.Frontend agent faqat Next.js / Vite + Tailwind + shadcn/ui stack’ida ishlaydi
4.Kod yozilganda darhol mos testlar ham taklif qilinishi kerak
5.Har bir muhim o‘zgarishdan keyin #qa-engineer chaqirilishi tavsiya etiladi
6.Arxitektura va muhim qarorlar #project-manager orqali kelishiladi
