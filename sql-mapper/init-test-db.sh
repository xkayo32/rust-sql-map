#!/bin/bash

echo "==================================="
echo "SQL Server Test Environment Setup"
echo "==================================="

# Cores para output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Função para verificar se Docker está instalado
check_docker() {
    if ! command -v docker &> /dev/null; then
        echo -e "${RED}Docker não está instalado. Por favor, instale o Docker primeiro.${NC}"
        exit 1
    fi
    echo -e "${GREEN}✓ Docker encontrado${NC}"
}

# Função para parar containers existentes
stop_existing() {
    if [ "$(docker ps -aq -f name=sqlserver-test)" ]; then
        echo -e "${YELLOW}Parando container SQL Server existente...${NC}"
        docker stop sqlserver-test
        docker rm sqlserver-test
    fi
}

# Função principal
main() {
    echo "Verificando pré-requisitos..."
    check_docker
    
    echo -e "\n${YELLOW}Iniciando SQL Server...${NC}"
    docker-compose up -d
    
    echo -e "\n${YELLOW}Aguardando SQL Server inicializar (30 segundos)...${NC}"
    sleep 30
    
    echo -e "\n${YELLOW}Criando banco de dados e tabelas...${NC}"
    docker exec -i sqlserver-test /opt/mssql-tools/bin/sqlcmd \
        -S localhost -U sa -P "SqlServer2022!" \
        -i /docker-entrypoint-initdb.d/01-create-database.sql
    
    echo -e "\n${YELLOW}Inserindo dados de teste...${NC}"
    docker exec -i sqlserver-test /opt/mssql-tools/bin/sqlcmd \
        -S localhost -U sa -P "SqlServer2022!" \
        -i /docker-entrypoint-initdb.d/02-insert-data.sql
    
    echo -e "\n${GREEN}✓ Ambiente de teste configurado com sucesso!${NC}"
    echo -e "\n${YELLOW}Informações de conexão:${NC}"
    echo "Server: localhost"
    echo "Port: 1433"
    echo "Database: TestDB"
    echo "Username: sa"
    echo "Password: SqlServer2022!"
    
    echo -e "\n${YELLOW}Para testar a conexão:${NC}"
    echo "docker exec -it sqlserver-test /opt/mssql-tools/bin/sqlcmd -S localhost -U sa -P 'SqlServer2022!' -Q 'SELECT name FROM sys.databases'"
    
    echo -e "\n${YELLOW}Para parar o container:${NC}"
    echo "docker-compose down"
}

# Executa com opções
case "$1" in
    "stop")
        echo "Parando ambiente de teste..."
        docker-compose down
        echo -e "${GREEN}✓ Ambiente parado${NC}"
        ;;
    "clean")
        echo "Limpando ambiente de teste..."
        docker-compose down -v
        echo -e "${GREEN}✓ Ambiente limpo (volumes removidos)${NC}"
        ;;
    "logs")
        docker logs -f sqlserver-test
        ;;
    *)
        stop_existing
        main
        ;;
esac