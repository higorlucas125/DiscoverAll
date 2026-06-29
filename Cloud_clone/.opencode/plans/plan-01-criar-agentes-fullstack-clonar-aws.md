# Plan 01: Criar Agentes Fullstack para Clone AWS

## Objetivo

Criar a estrutura de agentes opencode e instruções para desenvolver um ecossistema
que clona serviços AWS (ECS, EC2, API Gateway, CloudWatch, Load Balancer, S3, IAM)
usando Rust/Axum no backend, React/Vite no frontend, DynamoDB Local, e Kubernetes.

## Stack Definida

| Camada | Tecnologia |
|--------|-----------|
| Backend | Rust + Axum + Tokio |
| Frontend | Vite + React + TypeScript + TailwindCSS |
| Banco | DynamoDB Local (mock via docker) |
| Infra | Docker + Kubernetes + Helm |
| Metodologia | Clean Architecture |
| Estrutura | Monorepo docs + repositórios separados por serviço |

## Serviços

| Repositório | Descrição |
|-------------|-----------|
| aws-clone-iam | Autenticação JWT (mock IAM) |
| aws-clone-ec2 | Gerenciamento de instâncias computacionais |
| aws-clone-ecs | Orquestração de containers |
| aws-clone-api-gateway | Proxy e roteamento de APIs |
| aws-clone-elb | Load balancer |
| aws-clone-s3 | Object storage |
| aws-clone-cloudwatch | Logs, métricas e alertas |
| aws-clone-console | Dashboard React/Vite unificado |

## Estrutura de Cada Serviço Rust

```
aws-clone-<serviço>/
├── Cargo.toml
├── Dockerfile
├── src/
│   ├── main.rs
│   ├── domain/         → Entidades, regras de negócio
│   ├── application/    → Use cases, portas (traits)
│   ├── infrastructure/ → Repositórios, DynamoDB, HTTP
│   └── presentation/   → Handlers Axum, OpenAPI
├── tests/
└── helm/
```

## Agentes

| Agente | Modo | Função |
|--------|------|--------|
| aws-architect | primary (default) | Orquestra o projeto, delega tarefas, revisa PRs |
| aws-backend-dev | subagent | Cria serviços Rust com Clean Architecture |
| aws-frontend-dev | subagent | Cria dashboard React/Vite AWS-like |

## Arquivos a Criar

- `opencode.json` — Config principal
- `agent/aws-architect.md` — Agente principal
- `agent/aws-backend-dev.md` — Subagente Rust
- `agent/aws-frontend-dev.md` — Subagente React
- `instructions/ARCHITECTURE.md` — Mapa do ecossistema
- `instructions/BACKEND-RULES.md` — Regras Rust + Clean Arch
- `instructions/FRONTEND-RULES.md` — Regras React/Vite
- `instructions/INFRA-RULES.md` — Regras Docker/K8s

## Ordem de Criação

1. `opencode.json`
2. `instructions/ARCHITECTURE.md`
3. `instructions/BACKEND-RULES.md`
4. `instructions/FRONTEND-RULES.md`
5. `instructions/INFRA-RULES.md`
6. `agent/aws-architect.md`
7. `agent/aws-backend-dev.md`
8. `agent/aws-frontend-dev.md`

## Próximos Planos (previstos)

- plan-02: Criar serviço aws-clone-iam (autenticação)
- plan-03: Criar serviço aws-clone-s3 (object storage)
- plan-04: Criar console frontend aws-clone-console
- plan-NN: Demais serviços (EC2, ECS, API Gateway, ELB, CloudWatch)
