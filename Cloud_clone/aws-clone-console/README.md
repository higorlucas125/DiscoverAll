# AWS Clone Console

Dashboard React/Vite que simula o console web da AWS, fornecendo uma interface unificada para todos os serviços mock do ecossistema **aws-clone**.

> Este repositório faz parte de um ecossistema maior que inclui 7 microsserviços backend (Rust/Axum) simulando serviços AWS como IAM, S3, EC2, ECS, API Gateway, ELB e CloudWatch.

---

## 🚀 Início Rápido

Suba o ambiente completo com um único comando:

```bash
./scripts/start.sh
```

Este script faz tudo automaticamente:
1. Verifica pré-requisitos (Docker, Node.js, npm)
2. Sobe o DynamoDB Local + serviços backend com `docker compose up -d`
3. Instala dependências do frontend (se necessário)
4. Inicia o servidor de desenvolvimento Vite em `http://localhost:5173`
5. Abre o navegador automaticamente 🎉

Acesse **http://localhost:5173** e pronto!

### Comandos Úteis do Script

```bash
./scripts/start.sh              # Sobe tudo (back + front)
./scripts/start.sh --build      # Sobe com rebuild das imagens Docker
./scripts/start.sh --backend    # Sobe apenas os backends
./scripts/start.sh --frontend   # Sobe apenas o frontend
./scripts/start.sh --stop       # Para todos os containers
./scripts/start.sh --reset      # Para tudo e limpa os dados
./scripts/start.sh --help       # Mostra ajuda completa
```

### Manualmente (passo a passo)

Caso prefira fazer tudo manualmente:

```bash
# 1. Suba o DynamoDB e os serviços backend
docker compose up -d

# 2. Instale as dependências do frontend
cd aws-clone-console
npm install

# 3. Inicie o servidor de desenvolvimento
npm run dev
```

### Teste Inicial — Criar um Usuário e um Bucket S3

**Passo 1 — Crie uma conta**
1. Abra http://localhost:5173
2. Clique na aba **"Create Account"**
3. Preencha:
   - **Name**: `Admin`
   - **Email**: `admin@example.com`
   - **Password**: `admin123`
   - **Confirm Password**: `admin123`
4. Clique em **"Create Account"**
5. Você será redirecionado ao **Dashboard** 🎉

**Passo 2 — Crie um bucket S3**
1. No menu lateral, clique em **S3** (ícone 🪣)
2. Clique em **"+ Create Bucket"**
3. Digite o nome: `meu-primeiro-bucket`
4. Clique em **"Create"**

**Passo 3 — Faça upload de um arquivo**
1. Clique no bucket recém-criado
2. Clique em **"+ Upload"**
3. Selecione qualquer arquivo do seu computador
4. Pronto! O arquivo aparecerá na lista.

**Passo 4 — Explore**
- Volte ao **Dashboard** para ver os cards de resumo
- Clique em **IAM > Users** (apenas admin) para listar usuários
- Clique em **IAM > Profile** para ver seus dados
- Navegue pelos serviços **EC2**, **ECS**, **API Gateway**, **ELB** e **CloudWatch** (páginas placeholder)

---

## 🔧 Solução de Problemas

| Problema | Solução |
|----------|---------|
| `docker compose up -d` falha | Certifique-se de que o Docker está instalado e rodando |
| Porta 3001 ou 3006 ocupada | Mude as portas no `docker-compose.yml` ou pare os processos concorrentes |
| Tela em branco no frontend | Verifique se o backend está rodando: `curl http://localhost:3001/api/v1/iam/auth/me` |
| Erro de conexão com DynamoDB | Aguarde o DynamoDB iniciar: `docker compose logs dynamodb-local` |
| Token expirado | Faça login novamente em http://localhost:5173/login |

---

## 🏗 Visão Geral do Ecossistema

```
                    ┌──────────────┐
                    │ aws-clone-    │
                    │ console       │ ← Você está aqui
                    │ (React/Vite)  │
                    └──────┬───────┘
                           │ HTTPS
                           ▼
                  ┌─────────────────┐
                  │ aws-clone-       │
                  │ api-gateway      │
                  │ (Rust/Axum)      │ ← Planejado
                  └──┬───┬───┬───┬──┘
                     │   │   │   │
            ┌────────┘   │   │   └────────┐
            ▼            ▼   ▼            ▼
   ┌────────────┐  ┌──────────┐  ┌──────────────┐
   │ aws-clone- │  │ aws-clone│  │ aws-clone-   │
   │ iam  ✅    │  │ ec2  ⏳  │  │ ecs    ⏳     │
   └────────────┘  └──────────┘  └──────────────┘
   ┌────────────┐  ┌──────────┐  ┌──────────────┐
   │ aws-clone- │  │ aws-clone│  │ aws-clone-   │
   │ s3    ✅   │  │ elb  ⏳  │  │ cloudwatch ⏳ │
   └────────────┘  └──────────┘  └──────────────┘

  ✅ = Implementado  |  ⏳ = Planejado
```

---

## 📦 Serviços do Ecossistema

| Repositório | Status | Descrição | Porta |
|-------------|--------|-----------|-------|
| `aws-clone-iam` | ✅ **Concluído** | Autenticação JWT (mock IAM) | `3001` |
| `aws-clone-s3` | ✅ **Concluído** | Armazenamento de objetos | `3006` |
| `aws-clone-ec2` | ⏳ Planejado | Gerenciamento de instâncias | `3002` |
| `aws-clone-ecs` | ⏳ Planejado | Orquestração de containers | `3003` |
| `aws-clone-api-gateway` | ⏳ Planejado | Proxy e roteamento de APIs | `3004` |
| `aws-clone-elb` | ⏳ Planejado | Balanceador de carga | `3005` |
| `aws-clone-cloudwatch` | ⏳ Planejado | Logs, métricas e alertas | `3007` |
| `aws-clone-console` | ✅ **Em desenvolvimento** | Dashboard React/Vite | `5173` |

---

## 🧠 Arquitetura dos Backends (Rust/Axum)

Cada serviço backend segue **Clean Architecture** com 4 camadas isoladas:

```
src/
├── main.rs                → Configuração do Axum, injeção de dependências
├── domain/                → Independente de frameworks
│   ├── entities.rs        → Entidades do domínio (User, Bucket, Object, etc.)
│   ├── value_objects.rs   → Objetos de valor imutáveis (Email, Password, BucketName, etc.)
│   └── errors.rs          → Erros de domínio (DomainError, S3Error)
├── application/           → Casos de uso
│   ├── use_cases/         → RegisterUser, LoginUser, CreateBucket, PutObject, etc.
│   └── ports/             → Traits (UserRepository, BucketRepository, ObjectRepository)
├── infrastructure/        → Implementações concretas
│   ├── repositories/      → DynamoDB (DynamoDbUserRepo, DynamoDbBucketRepo, etc.)
│   ├── config.rs          → Configuração via variáveis de ambiente
│   ├── jwt/               → Serviço JWT (geração/validação de tokens)
│   └── password/          → Hash de senhas (bcrypt)
└── presentation/          → Interface HTTP (Axum)
    ├── routes.rs          → Definição de rotas
    ├── handlers/          → Handlers HTTP (sem lógica de negócio)
    ├── dtos/              → DTOs de requisição e resposta
    ├── middleware/        → Middleware de autenticação (validação JWT)
    ├── errors.rs          → Mapeamento de erros de domínio para códigos HTTP
    └── openapi.rs         → Documentação OpenAPI/Swagger
```

### Regras da Clean Architecture

1. **Domínio nunca depende de infraestrutura** — `domain/` não importa nada de `infrastructure/` ou `presentation/`
2. **Ports são traits** — definidas em `application/ports/`, implementadas em `infrastructure/`
3. **Use cases são structs** — recebem ports via injeção no construtor
4. **Handlers são enxutos** — chamam use cases, não contêm lógica de negócio
5. **DTOs separados das entidades** — requisição/resposta não vazam entidades de domínio
6. **Erros mapeados** — erros de domínio viram códigos HTTP em `presentation/`

---

## ✅ aws-clone-iam (Porta 3001)

Serviço de autenticação JWT mock do IAM. **Completamente implementado**.

### Endpoints

| Método | Rota | Descrição | Autenticação |
|--------|------|-----------|-------------|
| `POST` | `/api/v1/iam/auth/register` | Registrar novo usuário | ❌ Pública |
| `POST` | `/api/v1/iam/auth/login` | Login (retorna JWT) | ❌ Pública |
| `GET` | `/api/v1/iam/auth/me` | Dados do usuário atual | ✅ Token Bearer |
| `POST` | `/api/v1/iam/auth/refresh` | Renovar token | ✅ Token Bearer |
| `GET` | `/api/v1/iam/users` | Listar usuários (admin) | ✅ Token Bearer |
| `GET` | `/api/v1/iam/users/:id` | Buscar usuário por ID | ✅ Token Bearer |
| `PUT` | `/api/v1/iam/users/:id` | Atualizar usuário | ✅ Token Bearer |
| `DELETE` | `/api/v1/iam/users/:id` | Deletar usuário | ✅ Token Bearer |

### Regras de Negócio

- O **primeiro usuário registrado** torna-se automaticamente `admin`
- Senhas são hashadas com **bcrypt** (custo fator 12)
- Tokens JWT expiram em **15 minutos** (configurável)
- Refresh tokens expiram em **7 dias** (configurável)
- Validações de domínio: email precisa conter `@`, senha mínimo 8 caracteres, nome máximo 100 caracteres

### Estrutura de Arquivos

```
src/
├── main.rs
├── domain/
│   ├── entities.rs          → User, Session
│   ├── value_objects.rs     → Email, Password, Name, Token, UserRole
│   └── errors.rs            → DomainError (NotFound, AlreadyExists, InvalidCredentials, etc.)
├── application/
│   ├── ports/
│   │   └── user_repository.rs  → Trait UserRepository (CRUD)
│   └── use_cases/
│       ├── register_user.rs
│       ├── login_user.rs
│       ├── get_user.rs
│       ├── list_users.rs
│       ├── update_user.rs
│       ├── delete_user.rs
│       └── refresh_token.rs
├── infrastructure/
│   ├── config.rs
│   ├── repositories/
│   │   ├── schema.rs           → Constantes da tabela DynamoDB
│   │   └── dynamodb_user_repo.rs → Implementação DynamoDB
│   ├── password/
│   │   └── hasher.rs
│   └── jwt/
│       └── jwt_service.rs
└── presentation/
    ├── routes.rs
    ├── errors.rs
    ├── openapi.rs
    ├── handlers/
    │   ├── auth_handler.rs
    │   └── user_handler.rs
    └── middleware/
        └── auth_middleware.rs
```

---

## ✅ aws-clone-s3 (Porta 3006)

Serviço de armazenamento de objetos mock do S3. **Completamente implementado**.

### Endpoints

| Método | Rota | Descrição |
|--------|------|-----------|
| `POST` | `/api/v1/s3/buckets` | Criar bucket |
| `GET` | `/api/v1/s3/buckets` | Listar buckets do usuário |
| `GET` | `/api/v1/s3/buckets/:name` | Detalhes do bucket |
| `DELETE` | `/api/v1/s3/buckets/:name` | Deletar bucket (vazio) |
| `PUT` | `/api/v1/s3/buckets/:name/objects/:key` | Upload de objeto |
| `GET` | `/api/v1/s3/buckets/:name/objects/:key` | Download de objeto |
| `GET` | `/api/v1/s3/buckets/:name/objects` | Listar objetos (com filtro por prefixo) |
| `HEAD` | `/api/v1/s3/buckets/:name/objects/:key` | Head (metadados) |
| `DELETE` | `/api/v1/s3/buckets/:name/objects/:key` | Deletar objeto |

### Regras de Negócio

- Nomes de bucket: 3 a 63 caracteres, apenas letras minúsculas, dígitos e hífens, sem hífen no início ou fim
- Chaves de objeto: até 1024 caracteres
- Tamanho máximo de objeto: **4 MB** (configurável via `MAX_OBJECT_SIZE`)
- ETag gerado via **SHA256** do conteúdo
- Corpo dos objetos armazenado em **base64** no DynamoDB
- Bucket só pode ser deletado se estiver vazio
- Apenas o dono do bucket pode deletar objetos

### Estrutura de Arquivos

```
src/
├── main.rs
├── domain/
│   ├── entities.rs          → Bucket, Object
│   ├── value_objects.rs     → BucketName, ObjectKey, ContentType, Size
│   └── errors.rs            → S3Error
├── application/
│   ├── ports/
│   │   ├── bucket_repository.rs
│   │   └── object_repository.rs
│   └── use_cases/
│       ├── create_bucket.rs
│       ├── get_bucket.rs
│       ├── list_buckets.rs
│       ├── delete_bucket.rs
│       ├── put_object.rs
│       ├── get_object.rs
│       ├── list_objects.rs
│       ├── head_object.rs
│       └── delete_object.rs
├── infrastructure/
│   ├── config.rs
│   ├── jwt/
│   │   └── jwt_service.rs   → Apenas validação de tokens
│   └── repositories/
│       ├── schema.rs
│       ├── dynamodb_bucket_repo.rs
│       └── dynamodb_object_repo.rs
└── presentation/
    ├── routes.rs
    ├── errors.rs
    ├── openapi.rs
    ├── handlers/
    │   ├── bucket_handler.rs
    │   └── object_handler.rs
    └── middleware/
        └── auth_middleware.rs
```

---

## 🖥 aws-clone-console (Porta 5173)

Dashboard React/Vite unificado que consome todos os serviços do ecossistema.

### Funcionalidades Implementadas

- **Login/Registro** — Tela de autenticação com abas Entrar / Criar Conta
- **Dashboard** — Visão geral com cartões de resumo (serviços ativos, buckets, usuários)
- **Perfil do Usuário** — Informações da conta e segurança
- **Gerenciamento de Usuários** — Listagem de usuários (apenas admin) com tabela
- **Gerenciamento de Buckets S3** — Listar, criar, ver detalhes, upload, download e deletar objetos
- **Páginas Placeholder** — EC2, ECS, API Gateway, ELB, CloudWatch (Em Breve)

### Pilha Tecnológica

| Tecnologia | Versão | Finalidade |
|------------|--------|------------|
| React | ^19.2 | Biblioteca de interface |
| TypeScript | ~6.0 | Tipagem estática |
| Vite | ^8.1 | Empacotador / servidor de desenvolvimento |
| TailwindCSS | ^4.3 | Estilização |
| React Router | ^7.6 | Navegação SPA |
| TanStack Query | ^5.75 | Cache e gerenciamento de requisições |
| Axios | ^1.9 | Cliente HTTP |
| Zustand | ^5.0 | Estado global (autenticação) |

### Estrutura de Arquivos

```
src/
├── main.tsx                 → Ponto de entrada
├── App.tsx                  → Providers (QueryClient + Router)
├── index.css                → TailwindCSS + fontes
├── routes.tsx               → Definição de rotas
├── routes.lazy.tsx          → Componentes com carregamento lazy
├── components/
│   ├── layout/
│   │   ├── Shell.tsx        → Layout principal (Sidebar + Topbar + Conteúdo)
│   │   ├── Sidebar.tsx      → Navegação lateral estilo AWS
│   │   ├── Topbar.tsx       → Barra superior com informações do usuário
│   │   └── ProtectedRoute.tsx → Guarda de autenticação
│   ├── ui/                  → Sistema de Design
│   │   ├── Button.tsx
│   │   ├── Card.tsx
│   │   ├── Input.tsx
│   │   ├── Modal.tsx
│   │   └── Table.tsx
│   └── common/              → Estados genéricos
│       ├── Loading.tsx
│       ├── ErrorState.tsx
│       └── EmptyState.tsx
├── pages/
│   ├── LoginPage.tsx
│   ├── DashboardPage.tsx
│   ├── iam/
│   │   ├── UsersPage.tsx
│   │   └── ProfilePage.tsx
│   ├── s3/
│   │   ├── BucketsPage.tsx
│   │   └── BucketDetailPage.tsx
│   ├── ec2/InstancesPage.tsx          (placeholder)
│   ├── ecs/ClustersPage.tsx           (placeholder)
│   ├── api-gateway/ApiGatewayPage.tsx (placeholder)
│   ├── elb/LoadBalancersPage.tsx      (placeholder)
│   └── cloudwatch/CloudWatchPage.tsx  (placeholder)
├── hooks/
│   ├── useAuth.ts           → Login, Register, Me, ListUsers
│   ├── useBuckets.ts        → CRUD de buckets
│   └── useObjects.ts        → CRUD de objetos
├── services/
│   ├── api.ts               → Instância Axios + interceptadores (JWT, redirecionamento 401)
│   ├── auth.ts              → Chamadas à API IAM
│   └── s3.ts                → Chamadas à API S3
├── stores/
│   └── authStore.ts         → Zustand (token + usuário + persistência em localStorage)
├── types/
│   ├── auth.ts              → LoginRequest, TokenResponse, UserResponse
│   └── s3.ts                → BucketResponse, ObjectSummary, etc.
└── utils/
    ├── constants.ts         → NAV_ITEMS, SERVICE_COLORS
    └── formatters.ts        → formatDate, formatSize, truncateKey
```

### Layout (Estilo Console AWS)

```
┌──────────────────────────────────────┐
│ Topbar: Logo | Busca | Notificações   │
├──────────┬───────────────────────────┤
│ Sidebar  │  Conteúdo Principal       │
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

---

## 🐳 Infraestrutura

### Docker Compose

O arquivo `docker-compose.yml` na raiz do projeto orquestra:

```yaml
serviços:
  dynamodb-local:   # amazon/dynamodb-local:latest → porta 8000
  iam:              # aws-clone-iam → porta 3001
  s3:               # aws-clone-s3 → porta 3006
```

Cada serviço Rust usa **Docker multi-stage build** para imagens leves (~30MB).

### DynamoDB Local

- Endpoint: `http://localhost:8000`
- Tabelas criadas automaticamente via `ensure_table_exists()` no primeiro acesso
- Scripts de inicialização em `scripts/`:
  - `init-dynamodb.sh` (Bash + AWS CLI)
  - `init-dynamodb.py` (Python + boto3)

#### Tabelas

| Tabela | PK | SK | GSI | Uso |
|--------|----|----|-----|-----|
| `iam-users` | `pk` (USER#{id}) | `sk` (PROFILE#{id}) | `email-index` (EMAIL#{email}) | Usuários IAM |
| `s3-buckets` | `pk` (BUCKET#{nome}) | `sk` (METADATA#{nome}) | `gsi1` (owner_id) | Buckets S3 |
| `s3-objects` | `pk` (BUCKET#{nome}) | `sk` (OBJECT#{chave}) | — | Objetos S3 |

### Helm Charts (Kubernetes)

Cada serviço possui Helm chart em `helm/`:

```
helm/<servico>/
├── Chart.yaml
├── values.yaml
└── templates/
    ├── deployment.yaml     → 2 réplicas (mínimo)
    ├── service.yaml        → ClusterIP
    ├── ingress.yaml        → Rota /api/v1/<servico>/*
    ├── configmap.yaml      → Variáveis de ambiente
    ├── hpa.yaml            → Auto-escalonamento (CPU > 70%)
    └── serviceaccount.yaml
```

Recursos padrão: Request `100m CPU / 128Mi RAM`, Limit `500m CPU / 256Mi RAM`.

---

## 🔐 Autenticação

- O serviço IAM mock gera tokens **JWT** (assinados com `HS256`)
- Header HTTP: `Authorization: Bearer <token>`
- Todos os serviços validam JWT via **middleware Axum**
- Rotas públicas: `/api/v1/iam/auth/login` e `/api/v1/iam/auth/register`
- O frontend armazena o token no `localStorage` e anexa automaticamente via interceptador Axios
- Em caso de erro 401, o interceptador faz logout automático e redireciona para `/login`

---

## 🚀 Como Executar Localmente

### Pré-requisitos

- Docker e Docker Compose
- Node.js 20+ e npm
- Rust toolchain (para desenvolvimento backend)
- AWS CLI (opcional, para scripts DynamoDB)

### Passo a Passo

```bash
# 1. Suba o DynamoDB e os serviços backend
docker compose up -d

# 2. Inicialize as tabelas DynamoDB (opcional — são criadas automaticamente)
./scripts/init-dynamodb.sh

# 3. Instale as dependências do frontend
cd aws-clone-console
npm install

# 4. Execute o frontend
npm run dev

# 5. Acesse http://localhost:5173
```

### URLs de Desenvolvimento

| Serviço | URL |
|---------|-----|
| Console | http://localhost:5173 |
| API IAM | http://localhost:3001/api/v1/iam |
| API S3 | http://localhost:3006/api/v1/s3 |
| Swagger IAM | http://localhost:3001/api/v1/iam/swagger-ui/ |
| Swagger S3 | http://localhost:3006/api/v1/s3/swagger-ui/ |

### Proxy do Vite

O `vite.config.ts` já faz proxy das chamadas `/api/v1/iam` e `/api/v1/s3` para os respectivos backends:

```ts
proxy: {
  '/api/v1/iam': { target: 'http://localhost:3001', changeOrigin: true },
  '/api/v1/s3':  { target: 'http://localhost:3006', changeOrigin: true },
}
```

---

## 🧪 Testes

### Backend (Rust)

```bash
cd aws-clone-iam  # ou aws-clone-s3
cargo test        # Testes unitários (domínio + aplicação com mocks)
cargo clippy      # Lint
cargo fmt         # Formatação
```

Cada caso de uso (use case) possui testes unitários com **mocks das ports**. O domínio é testado sem dependências externas.

### Frontend

```bash
cd aws-clone-console
npm run test           # Vitest
npx tsc --noEmit       # Verificação de tipos
npm run lint           # Oxlint
```

---

## 📐 Convenções

### Nomenclatura

| Recurso | Padrão |
|---------|--------|
| Repositórios | `aws-clone-<nome>` |
| Containers Docker | `aws-clone-<nome>` |
| Helm releases | `aws-clone-<nome>` |
| Domínios K8s | `<nome>.aws-clone.local` |
| URLs de API | `/api/v1/<servico>/<recurso>` |
| Branches Git | `feature/<nome>`, `fix/<nome>`, `chore/<nome>` |

### Prefixo das APIs

```
GET    /api/v1/ec2/instances
POST   /api/v1/s3/buckets
GET    /api/v1/cloudwatch/metrics
```

---

## 🗺 Roteiro de Desenvolvimento

### Fase 1 — Base (Concluída ✅)
- [x] Definição da arquitetura e regras
- [x] **aws-clone-iam** — Autenticação JWT completa
- [x] **aws-clone-s3** — Armazenamento de objetos completo
- [x] **aws-clone-console** — Dashboard com login, IAM e S3

### Fase 2 — Expansão (Em planejamento)
- [ ] **aws-clone-ec2** — Gerenciamento de instâncias
- [ ] **aws-clone-ecs** — Orquestração de containers
- [ ] **aws-clone-elb** — Balanceador de carga
- [ ] **aws-clone-api-gateway** — Proxy de APIs
- [ ] **aws-clone-cloudwatch** — Logs, métricas e alertas

### Fase 3 — Infraestrutura
- [ ] Deploy via Helm em cluster Kind/Minikube
- [ ] CI/CD com GitHub Actions
- [ ] Ambiente multi-namespace no Kubernetes
- [ ] Testes E2E com Playwright

---

## 📄 Regras do Projeto

As regras detalhadas de desenvolvimento estão em `.opencode/instructions/`:

| Arquivo | Descrição |
|---------|-----------|
| `ARCHITECTURE.md` | Visão geral da arquitetura do ecossistema |
| `BACKEND-RULES.md` | Regras para serviços Rust/Axum + Clean Architecture |
| `FRONTEND-RULES.md` | Regras para o frontend React/Vite |
| `INFRA-RULES.md` | Regras para Docker, Kubernetes, Helm, DynamoDB |

---

## 🤝 Como Contribuir

1. Leia as regras em `.opencode/instructions/`
2. Crie um plano em `plans/` antes de implementar
3. Desenvolva seguindo Clean Architecture
4. Garanta que os testes passem (`cargo test`, `npx tsc --noEmit`)
5. Submeta um PR para revisão do arquiteto principal

---

## 📊 Status Atual do Projeto

- **Data**: Junho de 2026
- **Serviços implementados**: 2 de 7 (IAM, S3)
- **Frontend**: Funcional com login, dashboard, gerenciamento de usuários e buckets S3
- **Infraestrutura**: Docker Compose funcional, Helm charts prontos, DynamoDB Local configurado
- **Testes**: Mais de 100 testes unitários nos backends (domínio + aplicação com mocks)

---

*AWS Clone — Projeto educacional para estudo de Rust, Axum, React e arquitetura de microsserviços.*
