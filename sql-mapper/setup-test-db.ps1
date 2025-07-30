# PowerShell script para configurar banco de teste no Windows

Write-Host "Configurando banco de dados de teste..." -ForegroundColor Yellow

# Aguarda o SQL Server estar pronto
Write-Host "Aguardando SQL Server inicializar..." -ForegroundColor Yellow
Start-Sleep -Seconds 10

# Executa script de criação do banco
Write-Host "Criando banco de dados e tabelas..." -ForegroundColor Yellow
docker exec sqlserver-test /opt/mssql-tools18/bin/sqlcmd `
    -S localhost -U sa -P "SqlServer2022!" -C `
    -Q "CREATE DATABASE TestDB;" `
    -o /dev/null

# Cria schemas e tabelas
$createScript = Get-Content "test-data/01-create-database.sql" -Raw
$createScript = $createScript -replace "GO", ""
$statements = $createScript -split ";"

foreach ($statement in $statements) {
    if ($statement.Trim() -ne "") {
        docker exec sqlserver-test /opt/mssql-tools18/bin/sqlcmd `
            -S localhost -U sa -P "SqlServer2022!" -C `
            -Q "$statement;" `
            -o /dev/null 2>&1
    }
}

Write-Host "Estrutura criada!" -ForegroundColor Green

# Executa script de inserção de dados
Write-Host "Inserindo dados de teste..." -ForegroundColor Yellow
$insertScript = Get-Content "test-data/02-insert-data.sql" -Raw
$insertScript = $insertScript -replace "GO", ""
$statements = $insertScript -split ";"

foreach ($statement in $statements) {
    if ($statement.Trim() -ne "") {
        docker exec sqlserver-test /opt/mssql-tools18/bin/sqlcmd `
            -S localhost -U sa -P "SqlServer2022!" -C `
            -Q "$statement;" `
            -o /dev/null 2>&1
    }
}

Write-Host "Dados inseridos!" -ForegroundColor Green

# Verifica se funcionou
Write-Host "`nVerificando banco de dados..." -ForegroundColor Yellow
docker exec sqlserver-test /opt/mssql-tools18/bin/sqlcmd `
    -S localhost -U sa -P "SqlServer2022!" -C `
    -Q "SELECT COUNT(*) as Tabelas FROM TestDB.INFORMATION_SCHEMA.TABLES WHERE TABLE_TYPE = 'BASE TABLE';"

Write-Host "`nBanco de teste configurado com sucesso!" -ForegroundColor Green
Write-Host "`nInformações de conexão:" -ForegroundColor Cyan
Write-Host "  Server: localhost"
Write-Host "  Port: 1433"
Write-Host "  Database: TestDB"
Write-Host "  Username: sa"
Write-Host "  Password: SqlServer2022!"