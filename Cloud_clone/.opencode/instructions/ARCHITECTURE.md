# Arquitetura do Ecossistema AWS Clone

## Serviços

| Repositório | Descrição | Porta Padrão |
|-------------|-----------|-------------|
| aws-clone-iam | Autenticação JWT (mock IAM) | 3001 |
| aws-clone-ec2 | Gerenciamento de instâncias computacionais | 3002 |
| aws-clone-ecs | Orquestração de containers | 3003 |
| aws-clone-api-gateway | Proxy e roteamento de APIs | 3004 |
| aws-clone-elb | Load balancer | 3005 |
| aws-clone-s3 | Object storage | 3006 |
| aws-clone-cloudwatch | Logs, métricas e alertas | 3007 |
| aws-clone-console | Dashboard React/Vite unificado | 5173 |

## Padrão de Nomenclatura

- Repositórios: `aws-clone-<nome-do-servico>` (ex: `aws-clone-ecs`)
- Containers Docker: `aws-clone-<nome>`
- Helm releases: `aws-clone-<nome>`
- Domínios K8s: `<nome>.aws-clone.local`

## Comunicação Entre Serviços

```
                    ┌──────────────┐
                    │ aws-clone-    │
                    │ console       │
                    │ (React/Vite)  │
                    └──────┬───────┘
                           │ HTTPS
                           ▼
                  ┌─────────────────┐
                  │ aws-clone-       │
                  │ api-gateway      │
                  │ (Rust/Axum)      │
                  └──┬───┬───┬───┬──┘
                     │   │   │   │
            ┌────────┘   │   │   └────────┐
            ▼            ▼   ▼            ▼
   ┌────────────┐  ┌──────────┐  ┌──────────────┐
   │ aws-clone- │  │ aws-clone│  │ aws-clone-   │
   │ iam        │  │ ec2      │  │ ecs           │
   └────────────┘  └──────────┘  └──────────────┘
   ┌────────────┐  ┌──────────┐  ┌──────────────┐
   │ aws-clone- │  │ aws-clone│  │ aws-clone-   │
   │ s3         │  │ elb      │  │ cloudwatch    │
   └────────────┘  └──────────┘  └──────────────┘
```

## Prefixo de URLs (API)

Todas as APIs REST seguem o padrão:

```
/api/v1/<servico>/<recurso>
```

Exemplos:
- `GET /api/v1/ec2/instances`
- `POST /api/v1/s3/buckets`
- `GET /api/v1/cloudwatch/metrics`

## Autenticação

- IAM mock gera tokens JWT
- Todos os serviços validam JWT via middleware Axum
- Header: `Authorization: Bearer <token>`
- Rotas públicas: `/api/v1/iam/auth/login`, `/api/v1/iam/auth/register`

## Observabilidade

- aws-clone-cloudwatch centraliza:
  - Logs estruturados (JSON) de todos os serviços
  - Métricas via Prometheus
  - Alertas configuráveis
- Cada serviço expõe `/metrics` no formato Prometheus
