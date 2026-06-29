#!/bin/bash
# Script para criar as tabelas DynamoDB necessárias para o ecossistema aws-clone
# Uso: ./scripts/init-dynamodb.sh [endpoint]
# Exemplo: ./scripts/init-dynamodb.sh http://localhost:8000

set -euo pipefail

ENDPOINT="${1:-http://localhost:8000}"
REGION="us-east-1"

echo "🔧 Inicializando DynamoDB Local em $ENDPOINT..."

# Função para criar tabela
create_table() {
    local table_name="$1"
    local pk_name="$2"
    local pk_type="$3"
    local sk_name="$4"
    local sk_type="$5"
    local gsi1_pk="$6"
    local gsi1_pk_type="$7"
    local gsi1_sk="$8"
    local gsi1_sk_type="$9"

    echo "  📦 Criando tabela: $table_name..."

    # Verifica se a tabela já existe
    if aws dynamodb describe-table \
        --endpoint-url "$ENDPOINT" \
        --region "$REGION" \
        --table-name "$table_name" \
        --no-cli-pager 2>/dev/null; then
        echo "  ✅ Tabela $table_name já existe."
        return 0
    fi

    # Monta definição do GSI se fornecido
    local gsi_definition=""
    if [ -n "$gsi1_pk" ]; then
        gsi_definition="
            --global-secondary-indexes '[
                {
                    \"IndexName\": \"gsi1\",
                    \"KeySchema\": [
                        {\"AttributeName\": \"$gsi1_pk\", \"KeyType\": \"HASH\"},
                        {\"AttributeName\": \"$gsi1_sk\", \"KeyType\": \"RANGE\"}
                    ],
                    \"Projection\": {\"ProjectionType\": \"ALL\"},
                    \"ProvisionedThroughput\": {\"ReadCapacityUnits\": 5, \"WriteCapacityUnits\": 5}
                }
            ]'"
    fi

    # Cria a tabela
    eval aws dynamodb create-table \
        --endpoint-url "$ENDPOINT" \
        --region "$REGION" \
        --table-name "$table_name" \
        --attribute-definitions "[
            {\"AttributeName\": \"$pk_name\", \"AttributeType\": \"$pk_type\"},
            {\"AttributeName\": \"$sk_name\", \"AttributeType\": \"$sk_type\"}
            $(if [ -n \"$gsi1_pk\" ]; then echo ',{\"AttributeName\": \"'$gsi1_pk'\", \"AttributeType\": \"'$gsi1_pk_type'\"}'; fi)
            $(if [ -n \"$gsi1_sk\" ]; then echo ',{\"AttributeName\": \"'$gsi1_sk'\", \"AttributeType\": \"'$gsi1_sk_type'\"}'; fi)
        ]" \
        --key-schema "[
            {\"AttributeName\": \"$pk_name\", \"KeyType\": \"HASH\"},
            {\"AttributeName\": \"$sk_name\", \"KeyType\": \"RANGE\"}
        ]" \
        $gsi_definition \
        --billing-mode PAY_PER_REQUEST \
        --no-cli-pager

    echo "  ✅ Tabela $table_name criada com sucesso!"
}

# Tabela IAM - Users
create_table "iam-users" \
    "pk" "S" \
    "sk" "S" \
    "email" "S" \
    "pk" "S"

# Tabela S3 - Buckets
create_table "s3-buckets" \
    "pk" "S" \
    "sk" "S" \
    "gsi1_pk" "S" \
    "gsi1_sk" "S"

# Tabela S3 - Objects
create_table "s3-objects" \
    "pk" "S" \
    "sk" "S" \
    "" "" \
    "" ""

echo ""
echo "✅ Todas as tabelas foram criadas/verificadas com sucesso!"
echo ""
echo "Tabelas disponíveis:"
aws dynamodb list-tables --endpoint-url "$ENDPOINT" --region "$REGION" --no-cli-pager
