# Plan 03: Criar Serviço aws-clone-s3 (Object Storage)

## Objetivo

Criar o serviço de object storage mock do AWS S3, permitindo criar buckets,
fazer upload/download de objetos, e listar conteúdos via API REST.

## Especificação do Serviço

| Atributo | Valor |
|----------|-------|
| Repositório | `aws-clone-s3` |
| Porta | 3006 |
| Prefixo API | `/api/v1/s3` |
| Banco | DynamoDB Local (tabelas: `s3-buckets`, `s3-objects`) |
| Armazenamento | Metadata + conteúdo em DynamoDB (objetos até 400KB) |

## Endpoints da API

### Buckets

| Método | Rota | Descrição | Auth |
|--------|------|-----------|------|
| POST | `/api/v1/s3/buckets` | Criar bucket | JWT |
| GET | `/api/v1/s3/buckets` | Listar buckets | JWT |
| GET | `/api/v1/s3/buckets/:name` | Obter detalhes do bucket | JWT |
| DELETE | `/api/v1/s3/buckets/:name` | Deletar bucket (vazio) | JWT |
| PUT | `/api/v1/s3/buckets/:name` | Atualizar configuração do bucket | JWT |

### Objects

| Método | Rota | Descrição | Auth |
|--------|------|-----------|------|
| PUT | `/api/v1/s3/buckets/:name/objects/:key` | Upload/create object | JWT |
| GET | `/api/v1/s3/buckets/:name/objects/:key` | Download object | JWT |
| GET | `/api/v1/s3/buckets/:name/objects` | Listar objetos no bucket | JWT |
| DELETE | `/api/v1/s3/buckets/:name/objects/:key` | Deletar objeto | JWT |
| HEAD | `/api/v1/s3/buckets/:name/objects/:key` | Head object (metadata only) | JWT |

### Health

| Método | Rota | Descrição |
|--------|------|-----------|
| GET | `/api/v1/s3/health` | Health check |

## Estrutura Clean Architecture

```
aws-clone-s3/
├── Cargo.toml
├── Dockerfile
├── src/
│   ├── main.rs
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── entities.rs       → Bucket, Object
│   │   ├── value_objects.rs  → BucketName, ObjectKey, ContentType, Size
│   │   └── errors.rs         → S3Error (BucketNotFound, ObjectNotFound, etc.)
│   ├── application/
│   │   ├── mod.rs
│   │   ├── use_cases/
│   │   │   ├── mod.rs
│   │   │   ├── create_bucket.rs
│   │   │   ├── list_buckets.rs
│   │   │   ├── get_bucket.rs
│   │   │   ├── delete_bucket.rs
│   │   │   ├── put_object.rs
│   │   │   ├── get_object.rs
│   │   │   ├── list_objects.rs
│   │   │   ├── delete_object.rs
│   │   │   └── head_object.rs
│   │   └── ports/
│   │       ├── mod.rs
│   │       ├── bucket_repository.rs   → Trait BucketRepository
│   │       └── object_repository.rs   → Trait ObjectRepository
│   ├── infrastructure/
│   │   ├── mod.rs
│   │   ├── repositories/
│   │   │   ├── mod.rs
│   │   │   ├── dynamodb_bucket_repo.rs
│   │   │   ├── dynamodb_object_repo.rs
│   │   │   └── schema.rs           → Definição das tabelas DynamoDB
│   │   ├── jwt/
│   │   │   ├── mod.rs
│   │   │   └── jwt_service.rs      → Validação JWT (consome token do IAM)
│   │   └── config.rs               → Config via env vars
│   └── presentation/
│       ├── mod.rs
│       ├── routes.rs
│       ├── handlers/
│       │   ├── mod.rs
│       │   ├── bucket_handler.rs
│       │   └── object_handler.rs
│       ├── dtos/
│       │   ├── mod.rs
│       │   ├── bucket_dtos.rs      → CreateBucketRequest, BucketResponse, etc.
│       │   └── object_dtos.rs      → PutObjectRequest, ObjectResponse, ListObjectsResponse
│       ├── middleware/
│       │   ├── mod.rs
│       │   └── auth_middleware.rs  → Valida JWT (reaproveitar padrão do IAM)
│       ├── errors.rs               → Mapeamento S3Error → HTTP status codes
│       └── openapi.rs
├── tests/
│   ├── unit/
│   └── integration/
└── helm/
    ├── Chart.yaml
    ├── values.yaml
    └── templates/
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
tower-http = { version = "0.5", features = ["cors", "trace"] }
jsonwebtoken = "9"
uuid = { version = "1", features = ["v4"] }
aws-sdk-dynamodb = "1"
aws-config = "1"
utoipa = { version = "4", features = ["axum_extras"] }
utoipa-swagger-ui = { version = "7", features = ["axum"] }
chrono = { version = "0.4", features = ["serde"] }
async-trait = "0.1"
base64 = "0.22"
sha2 = "0.10"
hex = "0.4"

[dev-dependencies]
tower = { version = "0.4", features = ["util"] }
reqwest = { version = "0.12", features = ["json"] }
```

## Regras de Negócio

1. **Buckets**: nomes únicos por usuário, 3-63 caracteres, lowercase, sem espaços
2. **Objects**: key é o path completo (ex: `images/foto.png`), até 1024 caracteres
3. **Content-Type**: opcional no upload, default `application/octet-stream`
4. **Tamanho**: objetos limitados a 400KB (limite DynamoDB item)
5. **Listagem**: suporta prefix filter (`?prefix=images/`) e delimiter
6. **Bucket vazio**: só pode deletar bucket vazio (409 se tiver objetos)
7. **Ownership**: bucket pertence ao user que criou; só o owner pode deletar/alterar
8. **ETag**: gerado automaticamente via SHA256 do conteúdo
9. **LastModified**: timestamp atualizado no upload

## Configuração via Environment Variables

| Variável | Default | Descrição |
|----------|---------|-----------|
| `PORT` | `3006` | Porta do servidor |
| `DYNAMODB_ENDPOINT` | `http://localhost:8000` | Endpoint DynamoDB Local |
| `DYNAMODB_REGION` | `us-east-1` | Região AWS |
| `JWT_SECRET` | `aws-clone-dev-secret` | Chave para validar JWT (mesma do IAM) |
| `RUST_LOG` | `info` | Nível de log |
| `MAX_OBJECT_SIZE` | `409600` | Tamanho máximo do objeto em bytes |

## Tabelas DynamoDB

### s3-buckets
- PK: `BUCKET#<name>` (string)
- SK: `METADATA#<name>` (string)
- GSI1: `OWNER#<user_id>` → listar buckets por owner
- Atributos: name, owner_id, owner_email, created_at, updated_at, object_count

### s3-objects
- PK: `BUCKET#<bucket_name>` (string)
- SK: `OBJECT#<key>` (string)
- Atributos: key, bucket_name, content_type, content_length, etag, last_modified, owner_id, body (base64)

## Ordem de Implementação

1. Scaffold do projeto
2. `domain/` — Entidades, Value Objects, Erros
3. `application/ports/` — Traits BucketRepository e ObjectRepository
4. `application/use_cases/` — Todos os casos de uso
5. `infrastructure/config.rs` — Config
6. `infrastructure/repositories/` — DynamoDB implementations
7. `infrastructure/jwt/` — Serviço JWT (validação)
8. `presentation/dtos/` — DTOs
9. `presentation/handlers/` — Handlers Axum
10. `presentation/middleware/` — Auth middleware
11. `presentation/routes.rs` — Rotas
12. `presentation/errors.rs` — Error mapping
13. `presentation/openapi.rs` — OpenAPI docs
14. `src/main.rs` — Setup
15. Testes
16. Dockerfile + Helm

## Critérios de Aceite

- [ ] `POST /api/v1/s3/buckets` cria bucket e retorna 201
- [ ] `GET /api/v1/s3/buckets` lista buckets do usuário
- [ ] `PUT /api/v1/s3/buckets/:name/objects/:key` faz upload
- [ ] `GET /api/v1/s3/buckets/:name/objects/:key` faz download
- [ ] `GET /api/v1/s3/buckets/:name/objects` lista objetos com suporte a prefix
- [ ] `DELETE /api/v1/s3/buckets/:name/objects/:key` deleta objeto
- [ ] `DELETE /api/v1/s3/buckets/:name` deleta bucket (vazio)
- [ ] Bucket não vazio retorna 409 ao tentar deletar
- [ ] Rotas protegidas retornam 401 sem JWT
- [ ] Documentação OpenAPI em `/api/v1/s3/swagger`
- [ ] `cargo clippy` sem warnings
- [ ] `cargo test` passa

## Próximos Planos

- plan-04: Criar console frontend aws-clone-console (dashboard React/Vite)
