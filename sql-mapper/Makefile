# SQL Mapper - Makefile

.PHONY: help build run-cli run-backend run-frontend run-web install clean

help:
	@echo "SQL Mapper - Comandos disponíveis:"
	@echo "  make install      - Instala todas as dependências"
	@echo "  make build        - Compila todos os componentes"
	@echo "  make run-cli      - Executa o CLI"
	@echo "  make run-backend  - Executa o backend (API)"
	@echo "  make run-frontend - Executa o frontend (React)"
	@echo "  make run-web      - Executa backend e frontend simultaneamente"
	@echo "  make clean        - Remove arquivos de build"

install:
	@echo "Instalando dependências do Rust..."
	cargo fetch
	@echo "Instalando dependências do frontend..."
	cd web/frontend && npm install

build:
	@echo "Compilando CLI..."
	cargo build --release
	@echo "Compilando backend..."
	cd web/backend && cargo build --release
	@echo "Compilando frontend..."
	cd web/frontend && npm run build

run-cli:
	cargo run

run-backend:
	cd web/backend && cargo run

run-frontend:
	cd web/frontend && npm start

run-web:
	@echo "Iniciando backend e frontend..."
	@echo "Backend: http://localhost:8080"
	@echo "Frontend: http://localhost:3000"
	@make -j2 run-backend run-frontend

clean:
	cargo clean
	cd web/backend && cargo clean
	cd web/frontend && rm -rf build node_modules