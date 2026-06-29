# Regras de Desenvolvimento Frontend

## Stack

- Vite + React + TypeScript
- TailwindCSS para estilização
- React Router para navegação
- TanStack Query (React Query) para chamadas HTTP
- Axios para HTTP client
- Zustand para estado global
- Vitest + Testing Library para testes

## Estrutura do Projeto (aws-clone-console)

```
src/
├── main.tsx
├── App.tsx                  → Providers + Layout + Router
├── routes.tsx               → Definição de rotas
├── components/              → Componentes compartilhados
│   ├── layout/              → Sidebar, Topbar, Shell
│   ├── ui/                  → Button, Input, Card, Modal, Table
│   └── common/              → Loading, Error, Empty states
├── pages/                   → Páginas de cada serviço
│   ├── iam/                 → Login, Users, Roles
│   ├── ec2/                 → Instances, Launch wizard
│   ├── ecs/                 → Clusters, Tasks, Services
│   ├── api-gateway/         → APIs, Stages, Resources
│   ├── elb/                 → Load balancers, Target groups
│   ├── s3/                  → Buckets, Objects, Policies
│   └── cloudwatch/          → Dashboard, Logs, Alarms, Metrics
├── hooks/                   → Custom hooks
├── services/                → Axios instances + API calls
├── stores/                  → Zustand stores
├── types/                   → TypeScript interfaces/DTOs
└── utils/                   → Formatters, validators, constants
```

## Layout AWS Console

```
┌──────────────────────────────────────┐
│ Topbar: Logo | Search | Notifications │
├──────────┬───────────────────────────┤
│ Sidebar  │  Main Content             │
│          │                           │
│ ☰ IAM    │  (Página ativa do        │
│ ☰ EC2    │   serviço selecionado)    │
│ ☰ ECS    │                           │
│ ☰ API    │                           │
│   Gateway│                           │
│ ☰ ELB    │                           │
│ ☰ S3     │                           │
│ ☰ CW     │                           │
│          │                           │
└──────────┴───────────────────────────┘
```

## Regras de Código

1. **Componentes puros** — props tipadas, sem efeitos colaterais
2. **Páginas consomem hooks** — hooks chamam services (TanStack Query)
3. **Estado global mínimo** — preferir estado local / React Query cache
4. **Tipagem estrita** — evitar `any`, usar `interface` e `type`
5. **Testes** — Vitest para lógica, Testing Library para componentes
6. **Consistência visual** — usar componentes `ui/` em vez de HTML puro
7. **Todas as chamadas API passam pelo `services/`** — nunca Axios direto em páginas
8. **Loading/Error states obrigatórios** — toda página trata loading, empty e error

## Comunicação com Backend

```typescript
// services/api.ts
const api = axios.create({
  baseURL: import.meta.env.VITE_API_GATEWAY_URL || '/api/v1',
})

api.interceptors.request.use((config) => {
  const token = useAuthStore.getState().token
  if (token) config.headers.Authorization = `Bearer ${token}`
  return config
})
```

## URLs das APIs (avulsas para dev)

Cada serviço pode ser chamado diretamente durante desenvolvimento:

| Serviço | URL Base |
|---------|----------|
| IAM | `http://localhost:3001/api/v1/iam` |
| EC2 | `http://localhost:3002/api/v1/ec2` |
| ECS | `http://localhost:3003/api/v1/ecs` |
| API Gateway | `http://localhost:3004/api/v1/gateway` |
| ELB | `http://localhost:3005/api/v1/elb` |
| S3 | `http://localhost:3006/api/v1/s3` |
| CloudWatch | `http://localhost:3007/api/v1/cloudwatch` |

## Testes

```bash
npm run test        # Vitest
npm run test:e2e    # Playwright (futuro)
npm run lint        # ESLint
npx tsc --noEmit    # Type check
```
