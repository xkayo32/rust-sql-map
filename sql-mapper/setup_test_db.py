import pyodbc
import time
import sys

# Configurações de conexão
server = 'localhost,1433'
username = 'sa'
password = 'SqlServer2022!'

# Tenta diferentes drivers
drivers = [
    '{ODBC Driver 18 for SQL Server}',
    '{ODBC Driver 17 for SQL Server}',
    '{SQL Server Native Client 11.0}',
    '{SQL Server}'
]

driver = None
for d in drivers:
    try:
        test_conn = f'DRIVER={d};SERVER={server};DATABASE=master;UID={username};PWD={password};TrustServerCertificate=yes'
        pyodbc.connect(test_conn)
        driver = d
        print(f"Driver encontrado: {d}")
        break
    except:
        continue

if not driver:
    print("Nenhum driver SQL Server encontrado!")
    print("Instale um dos seguintes:")
    print("- ODBC Driver 18 for SQL Server")
    print("- ODBC Driver 17 for SQL Server")
    sys.exit(1)

print("Aguardando SQL Server inicializar...")
time.sleep(5)

# Conecta ao master
try:
    conn_str = f'DRIVER={driver};SERVER={server};DATABASE=master;UID={username};PWD={password};TrustServerCertificate=yes'
    conn = pyodbc.connect(conn_str)
    cursor = conn.cursor()
    print("[OK] Conectado ao SQL Server")
except Exception as e:
    print(f"[ERRO] Erro ao conectar: {e}")
    print("\nCertifique-se de que:")
    print("1. O Docker está rodando")
    print("2. O container sqlserver-test está ativo")
    print("3. Você tem o ODBC Driver 17 for SQL Server instalado")
    sys.exit(1)

# Cria o banco TestDB
try:
    cursor.execute("IF EXISTS (SELECT name FROM sys.databases WHERE name = 'TestDB') DROP DATABASE TestDB")
    cursor.execute("CREATE DATABASE TestDB")
    conn.commit()
    print("[OK] Banco TestDB criado")
except Exception as e:
    print(f"[ERRO] Erro ao criar banco: {e}")

# Conecta ao TestDB
conn.close()
conn_str = f'DRIVER={driver};SERVER={server};DATABASE=TestDB;UID={username};PWD={password};TrustServerCertificate=yes'
conn = pyodbc.connect(conn_str)
cursor = conn.cursor()

# Lê e executa o script de criação
print("[INFO] Criando estrutura do banco...")
with open('test-data/01-create-database.sql', 'r', encoding='utf-8') as f:
    sql_script = f.read()
    
# Remove GOs e divide em statements
statements = [s.strip() for s in sql_script.replace('GO', '').split(';') if s.strip()]

for i, statement in enumerate(statements):
    try:
        if 'USE TestDB' not in statement and statement.strip():
            cursor.execute(statement)
            conn.commit()
    except Exception as e:
        if 'already exists' not in str(e):
            print(f"Aviso em statement {i}: {str(e)[:50]}...")

print("[OK] Estrutura criada com sucesso!")

# Lê e executa o script de dados
print("[INFO] Inserindo dados de teste...")
with open('test-data/02-insert-data.sql', 'r', encoding='utf-8') as f:
    sql_script = f.read()

# Para o script de inserção, vamos executar como um todo para manter as variáveis
try:
    cursor.execute(sql_script.replace('GO', ''))
    conn.commit()
    print("[OK] Dados inseridos com sucesso!")
except Exception as e:
    # Tenta executar statement por statement se falhar
    statements = [s.strip() for s in sql_script.replace('GO', '').split(';') if s.strip()]
    for statement in statements:
        try:
            if 'USE TestDB' not in statement and statement.strip():
                cursor.execute(statement)
                conn.commit()
        except Exception as e:
            pass

# Verifica o resultado
cursor.execute("SELECT COUNT(*) FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_TYPE = 'BASE TABLE'")
table_count = cursor.fetchone()[0]

cursor.execute("SELECT COUNT(*) FROM Sales.Orders")
order_count = cursor.fetchone()[0]

print(f"\n[OK] Banco configurado com sucesso!")
print(f"  - Tabelas criadas: {table_count}")
print(f"  - Pedidos de exemplo: {order_count}")
print(f"\nConexao:")
print(f"  Server: localhost")
print(f"  Port: 1433")
print(f"  Database: TestDB")
print(f"  Username: sa")
print(f"  Password: SqlServer2022!")

cursor.close()
conn.close()