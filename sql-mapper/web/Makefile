.PHONY: install run-backend run-frontend run-web build clean

install:
	@echo "Installing backend dependencies..."
	cd backend && cargo build
	@echo "Installing frontend dependencies..."
	cd frontend && npm install

run-backend:
	@echo "Starting backend server..."
	cd backend && cargo run

run-frontend:
	@echo "Starting frontend server..."
	cd frontend && npm start

run-web:
	@echo "Starting SQL Mapper Web..."
	@make -j 2 run-backend run-frontend

build:
	@echo "Building backend..."
	cd backend && cargo build --release
	@echo "Building frontend..."
	cd frontend && npm run build

clean:
	@echo "Cleaning backend..."
	cd backend && cargo clean
	@echo "Cleaning frontend..."
	cd frontend && rm -rf node_modules build