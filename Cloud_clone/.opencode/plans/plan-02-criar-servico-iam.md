# Plan 02: Criar Serviço aws-clone-iam (Autenticação JWT Mock IAM)

## Objetivo

Criar o primeiro serviço backend do ecossistema: `aws-clone-iam`, responsável por
autenticação JWT mock do AWS IAM. Este serviço é a base para todos os outros,
pois fornece tokens JWT que os demais serviços validarão via middleware.

## Especificação do Serviço

| Atributo | Valor |
|----------|-------|
| Repositório | `aws-clone-iam` |
| Porta | 3001 |
| Prefixo API | `/api/v1/iam` |
| Banco | DynamoDB Local (tabela: `iam-users`) |
| Autentação | JWT HS256 (mock, sem RSA) |

## Endpoints da API

### Públicos (sem autenticação)

| Método | Rota | Descrição |
|--------|------|-----------|
| POST | `/api/v1/iam/auth/register` | Criar novo usuário |
| POST | `/api/v1/iam/auth/login` | Login, retorna JWT |
| GET | `/api/v1/iam/health` | Health check |

### Protegidos (requerem JWT)

| Método | Rota | Descrição |
|--------|------|-----------|
| GET | `/api/v1/iam/users` | Listar usuários |
| GET | `/api/v1/iam/users/:id` | Obter usuário por ID |
| PUT | `/api/v1/iam/users/:id` | Atualizar usuário |
| DELETE | `/api/v1/iam/users/:id` | Deletar usuário |
| GET | `/api/v1/iam/auth/me` | Informações do usuário logado |
| POST | `/api/v1/iam/auth/refresh` | Renovar JWT |

## Estrutura Clean Architecture

```
aws-clone-iam/
├── Cargo.toml
├── Dockerfile
├── src/
│   ├── main.rs
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── entities.rs        → User, Session
│   │   ├── value_objects.rs   → Email, Password, Token
│   │   └── errors.rs          → DomainError (NotFound, Unauthorized, etc.)
│   ├── application/
│   │   ├── mod.rs
│   │   ├── use_cases/
│   │   │   ├── mod.rs
│   │   │   ├── register_user.rs
│   │   │   ├── login_user.rs
│   │   │   ├── get_user.rs
│   │   │   ├── list_users.rs
│   │   │   ├── update_user.rs
│   │   │   ├── delete_user.rs
│   │   │   └── refresh_token.rs
│   │   └── ports/
│   │       ├── mod.rs
│   │       └── user_repository.rs  → Trait UserRepository
│   ├── infrastructure/
│   │   ├── mod.rs
│   │   ├── repositories/
│   │   │   ├── mod.rs
│   │   │   ├── dynamodb_user_repo.rs
│   │   │   └── schema.rs          → Definição da tabela DynamoDB
│   │   ├── jwt/
│   │   │   ├── mod.rs
│   │   │   └── jwt_service.rs     → Implementação JWT (jsonwebtoken crate)
│   │   ├── password/
│   │   │   ├── mod.rs
│   │   │   └── hasher.rs          → Hash de senhas (bcrypt)
│   │   └── config.rs              → Config via env vars
│   └── presentation/
│       ├── mod.rs
│       ├── routes.rs              → Definição de todas as rotas
│       ├── handlers/
│       │   ├── mod.rs
│       │   ├── auth_handler.rs
│       │   └── user_handler.rs
│       ├── dtos/
│       │   ├── mod.rs
│       │   ├── auth_dtos.rs       → LoginRequest, RegisterRequest, TokenResponse
│       │   └── user_dtos.rs       → UserResponse, CreateUserRequest, UpdateUserRequest
│       ├── middleware/
│       │   ├── mod.rs
│       │   └── auth_middleware.rs → Extrai/valida JWT do header
│       ├── errors.rs              → Mapeamento DomainError → HTTP status codes
│       └── openapi.rs             → Documentação Utoipa
├── tests/
│   ├── common/
│   │   └── mod.rs                 → Helpers de teste (DynamoDB test container, etc.)
│   ├── integration/
│   │   ├── auth_test.rs
│   │   └── users_test.rs
│   └── unit/
│       ├── domain_test.rs
│       └── application_test.rs
└── helm/
    ├── Chart.yaml
    ├── values.yaml
    └── templates/
        ├── deployment.yaml
        ├── service.yaml
        ├── ingress.yaml
        ├── configmap.yaml
        ├── hpa.yaml
        └── serviceaccount.yaml
```

## Dependências (Cargo.toml)

```toml
[dependencies]
axum = "0.7"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "1"
anyhow = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["json", "env-filter"] }
tower-http = { version = "0.5", features = ["cors", "trace", "validate-request"] }
jsonwebtoken = "9"
bcrypt = "0.15"
uuid = { version = "1", features = ["v4"] }
aws-sdk-dynamodb = "1"
aws-config = "1"
utoipa = { version = "4", features = ["axum"] }
utoipa-swagger-ui = { version = "7", features = ["axum"] }
chrono = { version = "0.4", features = ["serde"] }
validator = { version = "0.17", features = ["derive"] }

[dev-dependencies]
tower = { version = "0.4", features = ["util"] }
axum-test = "16"
reqwest = { version = "0.12", features = ["json"] }
tokio-test = "0.4"
```

## Regras de Negócio

1. **Registro**: email único, senha com mínimo 8 caracteres, nome obrigatório
2. **Login**: email + senha → retorna access_token (15min) + refresh_token (7d)
3. **JWT**: payload contém `sub` (user_id), `email`, `name`, `exp`, `iat`
4. **Senhas**: armazenadas com bcrypt (cost 12)
5. **Refresh**: refresh_token válido por 7 dias, gera novo par de tokens
6. **Listagem**: apenas admins podem listar todos os usuários (role no JWT)
7. **Auto-registro**: primeiro usuário registrado torna-se admin automaticamente

## Configuração via Environment Variables

| Variável | Default | Descrição |
|----------|---------|-----------|
| `PORT` | `3001` | Porta do servidor |
| `DYNAMODB_ENDPOINT` | `http://localhost:8000` | Endpoint DynamoDB Local |
| `DYNAMODB_REGION` | `us-east-1` | Região AWS |
| `JWT_SECRET` | `aws-clone-dev-secret` | Chave para assinar JWT |
| `JWT_EXPIRATION_SECS` | `900` | Expiração do access token (15min) |
| `REFRESH_EXPIRATION_SECS` | `604800` | Expiração do refresh token (7d) |
| `RUST_LOG` | `info` | Nível de log |

## Ordem de Implementação

1. Scaffold do projeto (`cargo init`, Cargo.toml, estrutura de diretórios)
2. `domain/` — Entidades, Value Objects, Erros de domínio
3. `application/ports/` — Trait UserRepository
4. `application/use_cases/` — Casos de uso (register, login, get, list, update, delete, refresh)
5. `infrastructure/config.rs` — Config
6. `infrastructure/repositories/` — Implementação DynamoDB do UserRepository
7. `infrastructure/jwt/` — Serviço JWT
8. `infrastructure/password/` — Serviço de hash
9. `presentation/dtos/` — DTOs de request/response
10. `presentation/handlers/` — Handlers Axum
11. `presentation/middleware/` — Middleware de autenticação
12. `presentation/routes.rs` — Agrupamento de rotas
13. `presentation/errors.rs` — Mapeamento de erros
14. `presentation/openapi.rs` — Documentação OpenAPI
15. `src/main.rs` — Setup do servidor, injeção de dependências
16. Testes unitários e de integração
17. Dockerfile
18. Helm chart

## Critérios de Aceite

- [ ] `POST /api/v1/iam/auth/register` cria usuário e retorna 201
- [ ] `POST /api/v1/iam/auth/login` retorna JWT válido
- [ ] `GET /api/v1/iam/auth/me` retorna dados do usuário logado
- [ ] Rotas protegidas retornam 401 sem token
- [ ] Rotas protegidas retornam 403 com token inválido
- [ ] Email duplicado retorna 409 Conflict
- [ ] Senha inválida retorna 401 Unauthorized
- [ ] Health check retorna 200
- [ ] Documentação OpenAPI disponível em `/api/v1/iam/swagger`
- [ ] `cargo clippy` sem warnings
- [ ] `cargo test` passa
- [ ] Dockerfile multi-stage funcional

## Próximos Planos

- plan-03: Criar serviço aws-clone-s3 (object storage)
