# Plan 04: Criar Console Frontend (aws-clone-console)

## Objetivo

Criar o dashboard React/Vite unificado que consome todos os serviços backend,
com layout AWS Console (Sidebar + Topbar + Main Content) e páginas para cada
serviço implementado.

## Especificação

| Atributo | Valor |
|----------|-------|
| Repositório | `aws-clone-console` |
| Porta Dev | 5173 (Vite) |
| Stack | Vite + React + TypeScript + TailwindCSS |
| API Base | `/api/v1` (ou URLs diretas em dev) |

## Endpoints Consumidos (fase 1)

### IAM
- `POST /api/v1/iam/auth/login` — Login
- `POST /api/v1/iam/auth/register` — Registrar
- `GET /api/v1/iam/auth/me` — Meus dados
- `GET /api/v1/iam/users` — Listar usuários (admin)
- `POST /api/v1/iam/auth/refresh` — Refresh token

### S3
- `GET /api/v1/s3/buckets` — Listar buckets
- `POST /api/v1/s3/buckets` — Criar bucket
- `GET /api/v1/s3/buckets/:name/objects` — Listar objetos
- `PUT /api/v1/s3/buckets/:name/objects/:key` — Upload
- `GET /api/v1/s3/buckets/:name/objects/:key` — Download
- `DELETE /api/v1/s3/buckets/:name/objects/:key` — Deletar objeto

## Estrutura do Projeto

```
aws-clone-console/
├── index.html
├── package.json
├── tsconfig.json
├── vite.config.ts
├── tailwind.config.ts
├── postcss.config.js
├── src/
│   ├── main.tsx                  → Entry point
│   ├── App.tsx                   → Providers + Router + Layout
│   ├── routes.tsx                → Rotas protegidas/públicas
│   ├── components/
│   │   ├── layout/
│   │   │   ├── Sidebar.tsx       → Sidebar com navegação por serviço
│   │   │   ├── Topbar.tsx        → Topo com logo, busca, notificações
│   │   │   ├── Shell.tsx         → Layout wrapper (Sidebar + Topbar + Content)
│   │   │   └── ProtectedRoute.tsx → Guard de autenticação
│   │   ├── ui/
│   │   │   ├── Button.tsx
│   │   │   ├── Input.tsx
│   │   │   ├── Card.tsx
│   │   │   ├── Table.tsx
│   │   │   └── Modal.tsx
│   │   └── common/
│   │       ├── Loading.tsx       → Spinner/Loading state
│   │       ├── ErrorState.tsx    → Error state
│   │       └── EmptyState.tsx    → Empty state
│   ├── pages/
│   │   ├── LoginPage.tsx         → Tela de login/register
│   │   ├── DashboardPage.tsx     → Home pós-login
│   │   ├── iam/
│   │   │   ├── UsersPage.tsx     → CRUD usuários (admin)
│   │   │   └── ProfilePage.tsx   → Perfil do usuário logado
│   │   ├── s3/
│   │   │   ├── BucketsPage.tsx   → Listar/criar buckets
│   │   │   └── BucketDetailPage.tsx → Objects dentro de um bucket
│   │   ├── ec2/                  → Placeholder
│   │   ├── ecs/                  → Placeholder
│   │   ├── api-gateway/         → Placeholder
│   │   ├── elb/                  → Placeholder
│   │   └── cloudwatch/          → Placeholder
│   ├── hooks/
│   │   ├── useAuth.ts           → Hook de autenticação (TanStack Query)
│   │   ├── useBuckets.ts        → Hook de buckets S3
│   │   └── useObjects.ts        → Hook de objetos S3
│   ├── services/
│   │   ├── api.ts               → Axios instance + interceptors
│   │   ├── auth.ts              → Chamadas API de auth
│   │   └── s3.ts                → Chamadas API de S3
│   ├── stores/
│   │   └── authStore.ts         → Zustand store (token + user)
│   ├── types/
│   │   ├── auth.ts              → Auth DTOs
│   │   └── s3.ts                → S3 DTOs
│   └── utils/
│       ├── formatters.ts        → Formatadores de data, tamanho
│       └── constants.ts         → Constantes (URLs, etc.)
```

## Layout AWS Console

```
┌────────────────────────────────────────────────┐
│ Topbar: [AWS Logo]  [🔍 Search]  [👤 User]     │
├──────────┬─────────────────────────────────────┤
│ Sidebar  │  Main Content                       │
│          │                                     │
│ ☰ Dashboard│  Breadcrumb > Current Page        │
│ ☰ IAM    │                                     │
│ ☰ EC2    │  [Page content with loading/        │
│ ☰ ECS    │   error/empty/success states]       │
│ ☰ API    │                                     │
│   Gateway│                                     │
│ ☰ ELB    │                                     │
│ ☰ S3     │                                     │
│ ☰ CW     │                                     │
│          │                                     │
└──────────┴─────────────────────────────────────┘
```

## Cores do Tema

| Elemento | Classe |
|----------|--------|
| Sidebar bg | `bg-gray-900` |
| Sidebar text | `text-gray-100` |
| Sidebar hover | `hover:bg-gray-700` |
| Topbar bg | `bg-gray-800` |
| Card bg | `bg-white dark:bg-gray-800` |
| Botão primário | `bg-orange-500 hover:bg-orange-600` |
| Botão danger | `bg-red-600 hover:bg-red-700` |

## Regras de Implementação

1. **Scaffold**: `npm create vite@latest aws-clone-console -- --template react-ts`
2. **Dependências**: react-router-dom, @tanstack/react-query, axios, zustand, tailwindcss
3. **Layout**: Sidebar com ícones dos serviços (usar emoji/Lucide), Topbar com info do usuário
4. **Autenticação**: LoginPage envia credenciais → armazena token no Zustand → redireciona para Dashboard
5. **Rotas protegidas**: ProtectedRoute verifica token, redireciona para /login se não autenticado
6. **Loading/Error/Empty**: Toda página trata os 3 estados
7. **Placeholders**: Serviços não implementados (EC2, ECS, etc.) mostram página "Em breve"
8. **S3 pages**: BucketsPage lista/cria buckets; BucketDetailPage lista faz upload/download/deleta objetos
9. **IAM pages**: UsersPage lista usuários (admin); ProfilePage mostra dados do usuário logado

## Ordem de Implementação

1. Scaffold Vite + dependências
2. `services/api.ts` — Axios instance com interceptors
3. `stores/authStore.ts` — Zustand store
4. `types/` — Interfaces
5. `components/ui/` — Button, Input, Card, Table, Modal
6. `components/common/` — Loading, ErrorState, EmptyState
7. `components/layout/` — Sidebar, Topbar, Shell, ProtectedRoute
8. `pages/LoginPage.tsx` — Login/Register
9. `pages/DashboardPage.tsx` — Home
10. `pages/iam/` — UsersPage, ProfilePage
11. `pages/s3/` — BucketsPage, BucketDetailPage
12. Placeholders para serviços não implementados
13. `hooks/` — useAuth, useBuckets, useObjects
14. `services/auth.ts`, `services/s3.ts`
15. `App.tsx` + `routes.tsx` + `main.tsx`
16. Testes
17. Verificar `npm run lint` e `npx tsc --noEmit`

## Critérios de Aceite

- [ ] Login com email/senha redireciona para Dashboard
- [ ] Register cria conta e loga automaticamente
- [ ] Sidebar mostra todos os serviços; clicar navega
- [ ] Sair (logout) limpa token e redireciona para login
- [ ] Rotas protegidas redirecionam para /login sem token
- [ ] BucketsPage lista buckets com botão criar
- [ ] BucketDetailPage lista objetos com upload/download/delete
- [ ] Loading states em todas as páginas
- [ ] Error states em todas as páginas
- [ ] Empty states em listas vazias
- [ ] `npx tsc --noEmit` sem erros
- [ ] `npm run lint` sem erros
