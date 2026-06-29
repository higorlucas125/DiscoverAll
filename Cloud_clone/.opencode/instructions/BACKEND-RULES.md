# Regras de Desenvolvimento Backend

## Stack

- Rust (edition 2024+)
- Axum para HTTP
- Tokio como runtime assíncrono
- DynamoDB Local (via crate `aws-sdk-dynamodb` com endpoint local)
- Utoipa para OpenAPI/Swagger
- Serde para serialização
- Thiserror + Anyhow para error handling
- Tracing para logs estruturados
- Tower para middleware (auth, rate-limit, CORS)

## Metodologia: Clean Architecture

```
src/
├── main.rs                → Setup Axum, injeção de dependências
├── domain/                → Independente de frameworks
│   ├── entities.rs        → Entidades do domínio
│   ├── value_objects.rs   → Value objects imutáveis
│   └── errors.rs          → Erros de domínio
├── application/           → Casos de uso
│   ├── use_cases/         → Lógica de aplicação
│   └── ports/             → Traits (interfaces) de saída
├── infrastructure/        → Implementações concretas
│   ├── repositories/      → DynamoDB, in-memory, etc.
│   ├── http_client/       → Clients HTTP para outros serviços
│   └── config.rs          → Configuração (env vars, secrets)
└── presentation/          → Interface com o mundo externo
    ├── routes.rs          → Definição de rotas Axum
    ├── handlers/          → Handlers HTTP
    ├── dtos/              → Data Transfer Objects (request/response)
    └── openapi.rs         → Documentação OpenAPI
```

## Regras de Código

1. **Domínio nunca depende de infraestrutura** — `domain/` não importa nada de `infrastructure/` ou `presentation/`
2. **Ports são traits** — definidas em `application/ports/`, implementadas em `infrastructure/`
3. **Use cases são structs** — recebem ports via injeção no construtor
4. **Handlers são thin** — chamam use cases, não contêm lógica
5. **DTOs separados das entidades** — request/response não vazam entidades de domínio
6. **Erros mapeados** — Erros de domínio viram HTTP status codes em `presentation/`
7. **Testes em cada camada**:
   - `domain/`: unit tests puros, sem mocks
   - `application/`: unit tests com mocks das ports
   - `infrastructure/`: integration tests com DynamoDB Local
   - `presentation/`: integration tests com Axum test helpers

## Convenções Rust

- Structs com `#[derive(Debug, Clone, PartialEq)]` quando aplicável
- Erros com `#[derive(thiserror::Error)]`
- Evitar `unwrap()` — sempre usar `?` ou `context()` do Anyhow
- Funções assíncronas com `async fn` e retorno `Result<T, AppError>`
- Nomes em inglês (código), comentários/rules files em português

## DynamoDB Local

- Endpoint: `http://localhost:8000` (docker)
- Cada serviço tem sua própria tabela
- Usar `aws-sdk-dynamodb` com `Region::Custom`
- Schema definido em `infrastructure/repositories/schema.rs`

## Testes

```bash
cargo test                    # Unit tests
cargo test --test integration # Integration tests
cargo clippy                  # Lint
cargo fmt                     # Formatação
```
