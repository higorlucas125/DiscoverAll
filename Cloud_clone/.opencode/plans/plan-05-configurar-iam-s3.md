# Plano 05: Configurar IAM e S3 para Funcionar Localmente

## Objetivo
Configurar o ecossistema `aws-clone-*` para executar localmente os serviços IAM (autenticação JWT) e S3 (object storage), com DynamoDB Local e frontend React integrado.

## Serviços Envolvidos
- **aws-clone-iam** (porta 3001) — Autenticação JWT mock
- **aws-clone-s3** (porta 3006) — Object storage mock
- **aws-clone-console** (porta 5173) — Dashboard React

## Passos

### 1. Docker Compose (infra local)
Criar `docker-compose.yml` na raiz do workspace com:
- `dynamodb-local` (porta 8000)
- `aws-clone-iam` (porta 3001, depende do dynamodb)
- `aws-clone-s3` (porta 3006, depende do dynamodb)

### 2. Script de Init do DynamoDB
Criar script `scripts/init-dynamodb.sh` para criar as tabelas:
- `iam-users` (PK: pk, SK: sk, GSI: email)
- `s3-buckets` (PK: pk, SK: sk, GSI: owner)
- `s3-objects` (PK: pk, SK: sk)

### 3. Ajuste no Frontend (Vite Proxy)
Configurar `vite.config.ts` para fazer proxy sem precisar do api-gateway:
- `/api/v1/iam` → `http://localhost:3001`
- `/api/v1/s3` → `http://localhost:3006`

### 4. Teste do Fluxo Completo
- Subir DynamoDB Local
- Executar init-dynamodb.sh
- Subir IAM e S3
- Registrar usuário (`POST /api/v1/iam/auth/register`)
- Login (`POST /api/v1/iam/auth/login`)
- Criar bucket (`POST /api/v1/s3/buckets`)
- Listar buckets (`GET /api/v1/s3/buckets`)
- Upload objeto (`PUT /api/v1/s3/buckets/:name/objects/:key`)
- Listar objetos (`GET /api/v1/s3/buckets/:name/objects`)

## Decisões Técnicas
- **Sem api-gateway por enquanto** — O proxy do Vite resolve para dev local
- **DynamoDB Local em container** — Dados não persistem entre execuções (intencional para dev)
- **JWT_SECRET fixo em dev** — `aws-clone-dev-secret` para simplificar
- **Tabelas criadas via AWS CLI** no script init-dynamodb.sh

## Arquivos a Criar/Modificar

| Arquivo | Ação |
|---------|------|
| `Cloud_clone/docker-compose.yml` | Criar |
| `Cloud_clone/scripts/init-dynamodb.sh` | Criar |
| `Cloud_clone/aws-clone-console/vite.config.ts` | Modificar (proxy) |

## Ordem de Implementação
1. docker-compose.yml
2. scripts/init-dynamodb.sh
3. Ajuste vite.config.ts
4. Build e teste
