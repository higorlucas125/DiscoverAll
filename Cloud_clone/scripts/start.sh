#!/bin/bash
# =============================================================================
#  start.sh — Script para subir todo o ecossistema aws-clone localmente
# =============================================================================
# Uso:
#   ./scripts/start.sh              # Sobe tudo (back + front)
#   ./scripts/start.sh --build      # Sobe tudo com rebuild dos backends
#   ./scripts/start.sh --backend    # Sobe apenas os backends
#   ./scripts/start.sh --frontend   # Sobe apenas o frontend
#   ./scripts/start.sh --stop       # Para todos os containers
#   ./scripts/start.sh --reset      # Para tudo, limpa dados e sobe de novo
# =============================================================================

set -euo pipefail

# ---- Cores para output ----
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# ---- Diretórios ----
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
CONSOLE_DIR="$ROOT_DIR/aws-clone-console"

# ---- Funções utilitárias ----
info()  { echo -e "${CYAN}[aws-clone]${NC} $1"; }
ok()    { echo -e "${GREEN}[✓]${NC} $1"; }
warn()  { echo -e "${YELLOW}[!]${NC} $1"; }
err()   { echo -e "${RED}[✗]${NC} $1"; }

check_prerequisites() {
    info "Verificando pré-requisitos..."

    if ! command -v docker &>/dev/null; then
        err "Docker não encontrado. Instale em: https://docs.docker.com/get-docker/"
        exit 1
    fi
    ok "Docker encontrado"

    if ! docker compose version &>/dev/null; then
        err "Docker Compose não encontrado. Verifique sua instalação do Docker."
        exit 1
    fi
    ok "Docker Compose encontrado"

    if ! command -v node &>/dev/null; then
        err "Node.js não encontrado. Instale em: https://nodejs.org/"
        exit 1
    fi
    ok "Node.js $(node -v) encontrado"

    if ! command -v npm &>/dev/null; then
        err "npm não encontrado."
        exit 1
    fi
    ok "npm $(npm -v) encontrado"
}

start_backend() {
    echo ""
    info "============================================"
    info "  Subindo serviços backend (Docker Compose)"
    info "============================================"
    echo ""

    cd "$ROOT_DIR"

    local build_flag=""
    if [ "${1:-}" = "--build" ]; then
        build_flag="--build"
        warn "Modo rebuild ativado — recompilando imagens Docker..."
    fi

    info "Executando: docker compose up -d $build_flag"
    docker compose up -d $build_flag

    # Aguarda os serviços ficarem saudáveis
    info "Aguardando serviços iniciarem..."
    info "  - dynamodb-local (porta 8000)"
    info "  - aws-clone-iam (porta 3001)"
    info "  - aws-clone-s3 (porta 3006)"

    # Aguarda o IAM ficar pronto
    local retries=30
    local i=0
    while [ $i -lt $retries ]; do
        if curl -sf http://localhost:3001/api/v1/iam/auth/me > /dev/null 2>&1; then
            ok "IAM está pronto em http://localhost:3001"
            break
        fi
        sleep 1
        i=$((i + 1))
    done
    if [ $i -eq $retries ]; then
        warn "Timeout aguardando IAM. Verifique: docker compose logs iam"
    fi

    # Aguarda o S3 ficar pronto
    i=0
    while [ $i -lt $retries ]; do
        if curl -sf http://localhost:3006/api/v1/s3/buckets > /dev/null 2>&1; then
            ok "S3 está pronto em http://localhost:3006"
            break
        fi
        sleep 1
        i=$((i + 1))
    done
    if [ $i -eq $retries ]; then
        warn "Timeout aguardando S3. Verifique: docker compose logs s3"
    fi

    ok "Backends prontos!"
}

start_frontend() {
    echo ""
    info "============================================"
    info "  Instalando dependências do frontend"
    info "============================================"
    echo ""

    cd "$CONSOLE_DIR"

    # Verifica se node_modules existe
    if [ ! -d "node_modules" ]; then
        info "Instalando dependências com npm install..."
        npm install
        ok "Dependências instaladas"
    else
        ok "Dependências já instaladas (node_modules existe)"
    fi

    echo ""
    info "============================================"
    info "  Iniciando servidor de desenvolvimento"
    info "============================================"
    echo ""
    info "Acesse: ${CYAN}http://localhost:5173${NC}"
    info "API IAM: ${CYAN}http://localhost:3001/api/v1/iam${NC}"
    info "API S3:  ${CYAN}http://localhost:3006/api/v1/s3${NC}"
    echo ""

    npm run dev &
    FRONTEND_PID=$!

    # Tenta abrir o navegador
    sleep 2
    if command -v xdg-open &>/dev/null; then
        xdg-open http://localhost:5173 2>/dev/null || true
    elif command -v open &>/dev/null; then
        open http://localhost:5173 2>/dev/null || true
    fi

    # Aguarda o frontend ser encerrado
    wait $FRONTEND_PID
}

stop_all() {
    echo ""
    info "Parando containers..."
    cd "$ROOT_DIR"
    docker compose down
    ok "Containers parados"

    # Mata processos do frontend (se houver)
    local vite_pid
    vite_pid=$(lsof -ti :5173 2>/dev/null || true)
    if [ -n "$vite_pid" ]; then
        kill "$vite_pid" 2>/dev/null || true
        ok "Servidor frontend na porta 5173 encerrado"
    fi
}

show_status() {
    echo ""
    info "============================================"
    info "  Status do Ecossistema"
    info "============================================"
    echo ""

    cd "$ROOT_DIR"
    docker compose ps 2>/dev/null || true

    echo ""
    info "URLs:"
    echo "  Console:    ${CYAN}http://localhost:5173${NC}"
    echo "  IAM API:    ${CYAN}http://localhost:3001/api/v1/iam${NC}"
    echo "  S3 API:     ${CYAN}http://localhost:3006/api/v1/s3${NC}"
    echo "  DynamoDB:   ${CYAN}http://localhost:8000${NC}"
    echo ""
    info "Para ver logs do backend:"
    echo "  docker compose logs -f iam"
    echo "  docker compose logs -f s3"
    echo "  docker compose logs -f dynamodb-local"
}

reset_all() {
    echo ""
    warn "============================================"
    warn "  Resetando todo o ambiente"
    warn "============================================"
    echo ""

    stop_all

    # Remove volumes do Docker
    info "Removendo volumes do Docker..."
    cd "$ROOT_DIR"
    docker compose down -v 2>/dev/null || true
    ok "Volumes removidos"

    # Remove node_modules (opcional)
    if [ -d "$CONSOLE_DIR/node_modules" ]; then
        warn "Removendo node_modules... (use --no-node para pular)"
        rm -rf "$CONSOLE_DIR/node_modules"
        ok "node_modules removido"
    fi

    echo ""
    info "Ambiente limpo. Execute ./scripts/start.sh para subir novamente."
}

# =============================================================================
#  Main
# =============================================================================

echo ""
echo -e "${CYAN}  _      _____  ___   ___   _   _  _____  _   _  _____ "
echo " / \    |  ___|/ _ \ / _ \ | \ | |/  ___|| \ | ||  ___|"
echo "/ _ \   | |_  | | | | | | ||  \| |\ \`--. |  \| || |__  "
echo "/ ___ \  |  _| | |_| | |_| || |\  | \`--. \| |\  ||  __| "
echo "/_/   \_\ |_|    \___/ \___/ |_| \_| \____/|_| \_||_|    "
echo -e "${NC}"
echo "  AWS Clone — Ecossistema de microsserviços Rust/Axum + React"
echo ""

# ---- Processamento de argumentos ----
case "${1:-}" in
    --stop)
        stop_all
        exit 0
        ;;
    --reset)
        reset_all
        exit 0
        ;;
    --backend)
        check_prerequisites
        start_backend "${2:-}"
        show_status
        exit 0
        ;;
    --frontend)
        check_prerequisites
        start_frontend
        exit 0
        ;;
    --build)
        check_prerequisites
        start_backend "--build"
        start_frontend
        ;;
    --help|-h)
        echo "Uso: $0 [opção]"
        echo ""
        echo "Opções:"
        echo "  (sem opção)    Sobe backends + frontend"
        echo "  --build        Sobe com rebuild das imagens Docker"
        echo "  --backend      Sobe apenas os backends"
        echo "  --frontend     Sobe apenas o frontend"
        echo "  --stop         Para todos os containers"
        echo "  --reset        Para tudo, limpa dados e encerra"
        echo "  --help, -h     Mostra esta ajuda"
        exit 0
        ;;
    *)
        # Padrão: sobe tudo
        check_prerequisites
        start_backend
        start_frontend
        ;;
esac
