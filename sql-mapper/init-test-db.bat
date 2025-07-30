@echo off
setlocal enabledelayedexpansion

echo ===================================
echo SQL Server Test Environment Setup
echo ===================================

:: Verifica se Docker está instalado
docker --version >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Docker não está instalado. Por favor, instale o Docker Desktop primeiro.
    pause
    exit /b 1
)
echo [OK] Docker encontrado

:: Verifica parâmetros
if "%1"=="stop" goto :stop
if "%1"=="clean" goto :clean
if "%1"=="logs" goto :logs

:: Para container existente se houver
echo.
echo Verificando containers existentes...
docker ps -aq -f name=sqlserver-test >nul 2>&1
if %errorlevel% equ 0 (
    echo Parando container SQL Server existente...
    docker stop sqlserver-test >nul 2>&1
    docker rm sqlserver-test >nul 2>&1
)

:: Inicia o SQL Server
echo.
echo Iniciando SQL Server...
docker-compose up -d
if %errorlevel% neq 0 (
    echo [ERROR] Falha ao iniciar SQL Server
    pause
    exit /b 1
)

:: Aguarda inicialização
echo.
echo Aguardando SQL Server inicializar (30 segundos)...
timeout /t 30 /nobreak >nul

:: Cria banco de dados
echo.
echo Criando banco de dados e tabelas...
docker exec -i sqlserver-test /opt/mssql-tools/bin/sqlcmd -S localhost -U sa -P "SqlServer2022!" -i /docker-entrypoint-initdb.d/01-create-database.sql
if %errorlevel% neq 0 (
    echo [ERROR] Falha ao criar banco de dados
    pause
    exit /b 1
)

:: Insere dados
echo.
echo Inserindo dados de teste...
docker exec -i sqlserver-test /opt/mssql-tools/bin/sqlcmd -S localhost -U sa -P "SqlServer2022!" -i /docker-entrypoint-initdb.d/02-insert-data.sql
if %errorlevel% neq 0 (
    echo [ERROR] Falha ao inserir dados
    pause
    exit /b 1
)

echo.
echo [OK] Ambiente de teste configurado com sucesso!
echo.
echo Informações de conexão:
echo   Server: localhost
echo   Port: 1433
echo   Database: TestDB
echo   Username: sa
echo   Password: SqlServer2022!
echo.
echo Para testar a conexão:
echo   docker exec -it sqlserver-test /opt/mssql-tools/bin/sqlcmd -S localhost -U sa -P "SqlServer2022!" -Q "SELECT name FROM sys.databases"
echo.
echo Para parar o container:
echo   init-test-db.bat stop
echo.
pause
exit /b 0

:stop
echo Parando ambiente de teste...
docker-compose down
echo [OK] Ambiente parado
pause
exit /b 0

:clean
echo Limpando ambiente de teste...
docker-compose down -v
echo [OK] Ambiente limpo (volumes removidos)
pause
exit /b 0

:logs
docker logs -f sqlserver-test
exit /b 0