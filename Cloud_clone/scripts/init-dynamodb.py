#!/usr/bin/env python3
"""
Script para criar as tabelas DynamoDB necessárias para o ecossistema aws-clone.
Uso: python3 scripts/init-dynamodb.py [endpoint]
"""

import sys
import json
import boto3

ENDPOINT = sys.argv[1] if len(sys.argv) > 1 else "http://localhost:8000"
REGION = "us-east-1"

dynamodb = boto3.resource("dynamodb", endpoint_url=ENDPOINT, region_name=REGION)
client = dynamodb.meta.client

tables_config = [
    {
        "TableName": "iam-users",
        "KeySchema": [
            {"AttributeName": "pk", "KeyType": "HASH"},
            {"AttributeName": "sk", "KeyType": "RANGE"},
        ],
        "AttributeDefinitions": [
            {"AttributeName": "pk", "AttributeType": "S"},
            {"AttributeName": "sk", "AttributeType": "S"},
            {"AttributeName": "gsi1_pk", "AttributeType": "S"},
            {"AttributeName": "gsi1_sk", "AttributeType": "S"},
        ],
        "GlobalSecondaryIndexes": [
            {
                "IndexName": "email-index",
                "KeySchema": [
                    {"AttributeName": "gsi1_pk", "KeyType": "HASH"},
                    {"AttributeName": "gsi1_sk", "KeyType": "RANGE"},
                ],
                "Projection": {"ProjectionType": "ALL"},
            }
        ],
        "BillingMode": "PAY_PER_REQUEST",
    },
    {
        "TableName": "s3-buckets",
        "KeySchema": [
            {"AttributeName": "pk", "KeyType": "HASH"},
            {"AttributeName": "sk", "KeyType": "RANGE"},
        ],
        "AttributeDefinitions": [
            {"AttributeName": "pk", "AttributeType": "S"},
            {"AttributeName": "sk", "AttributeType": "S"},
            {"AttributeName": "gsi1_pk", "AttributeType": "S"},
            {"AttributeName": "gsi1_sk", "AttributeType": "S"},
        ],
        "GlobalSecondaryIndexes": [
            {
                "IndexName": "gsi1",
                "KeySchema": [
                    {"AttributeName": "gsi1_pk", "KeyType": "HASH"},
                    {"AttributeName": "gsi1_sk", "KeyType": "RANGE"},
                ],
                "Projection": {"ProjectionType": "ALL"},
            }
        ],
        "BillingMode": "PAY_PER_REQUEST",
    },
    {
        "TableName": "s3-objects",
        "KeySchema": [
            {"AttributeName": "pk", "KeyType": "HASH"},
            {"AttributeName": "sk", "KeyType": "RANGE"},
        ],
        "AttributeDefinitions": [
            {"AttributeName": "pk", "AttributeType": "S"},
            {"AttributeName": "sk", "AttributeType": "S"},
        ],
        "BillingMode": "PAY_PER_REQUEST",
    },
]

print(f"🔧 Inicializando DynamoDB Local em {ENDPOINT}...")

for config in tables_config:
    table_name = config["TableName"]
    try:
        client.describe_table(TableName=table_name)
        print(f"  ✅ Tabela {table_name} já existe.")
    except client.exceptions.ResourceNotFoundException:
        print(f"  📦 Criando tabela: {table_name}...")
        client.create_table(**config)
        # Aguardar tabela ficar ativa
        waiter = client.get_waiter("table_exists")
        waiter.wait(TableName=table_name)
        print(f"  ✅ Tabela {table_name} criada com sucesso!")

print("\n✅ Todas as tabelas foram criadas/verificadas com sucesso!")
print("\nTabelas disponíveis:")
for table in client.list_tables()["TableNames"]:
    print(f"  - {table}")
