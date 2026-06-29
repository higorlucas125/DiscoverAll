# Regras de Infraestrutura

## Docker

### Build Multi-stage (Rust)

```dockerfile
FROM rust:1-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/<servico> /usr/local/bin/
EXPOSE <porta>
CMD ["<servico>"]
```

- Imagem final leve (slim/debian)
- Tags: `aws-clone/<servico>:latest`, `aws-clone/<servico>:<git-sha>`

### Docker Compose (desenvolvimento local)

```yaml
version: '3.8'
services:
  dynamodb-local:
    image: amazon/dynamodb-local
    ports: ["8000:8000"]

  iam:
    build: ../aws-clone-iam
    ports: ["3001:3001"]
    environment:
      - DYNAMODB_ENDPOINT=http://dynamodb-local:8000

  # ... demais serviços
```

## Kubernetes

### Cluster Local

- kind (Kubernetes in Docker) ou minikube
- Mínimo 4GB RAM alocada
- Ingress Controller: nginx-ingress

### Helm Chart Padrão

```
helm/<servico>/
├── Chart.yaml
├── values.yaml
├── templates/
│   ├── deployment.yaml    → Deploy com 2 réplicas (mínimo)
│   ├── service.yaml       → ClusterIP + porta
│   ├── ingress.yaml       → Rota /api/v1/<servico>/*
│   ├── configmap.yaml     → Variáveis de ambiente
│   ├── hpa.yaml           → Autoscaling (CPU > 70%)
│   └── serviceaccount.yaml
```

### Recursos (padrão)

- Request: 100m CPU / 128Mi RAM
- Limit: 500m CPU / 256Mi RAM
- HPA: 2-10 réplicas, CPU threshold 70%

## DynamoDB Local

- Container: `amazon/dynamodb-local`
- Porta: 8000
- Modo: `-jar DynamoDBLocal.jar -sharedDb`
- Dados persistem em volume Docker (opcional)
- Setup de tabelas via script init ou migration na primeira execução

## CI/CD (futuro)

- GitHub Actions
- Build + Test + Lint + Docker build + Push
- Helm deploy em kind/minikube

## Comandos Úteis

```bash
# Subir ambiente local
docker compose up -d

# Deploy serviço no K8s local
helm upgrade --install aws-clone-<servico> helm/<servico>

# Ver logs
kubectl logs -l app=aws-clone-<servico>

# Port-forward para debug
kubectl port-forward svc/aws-clone-<servico> <porta>:<porta>
```
