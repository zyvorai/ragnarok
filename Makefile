.PHONY: help dev build test clean deploy

help:
	@echo "KubeVM Studio - Development Commands"
	@echo ""
	@echo "  make dev        - Start development environment"
	@echo "  make build      - Build Docker images"
	@echo "  make test       - Run all tests"
	@echo "  make clean      - Clean build artifacts"
	@echo "  make deploy     - Deploy to Kubernetes"
	@echo "  make fmt        - Format code"
	@echo "  make lint       - Run linters"

dev:
	docker-compose up

dev-bg:
	docker-compose up -d

dev-down:
	docker-compose down

build:
	docker build -t kubevm-studio-backend:latest ./backend
	docker build -t kubevm-studio-frontend:latest ./frontend

test:
	@echo "Running backend tests..."
	cd backend && cargo test
	@echo "Running frontend tests..."
	cd frontend && npm test

test-backend:
	cd backend && cargo test

test-frontend:
	cd frontend && npm test

clean:
	cd backend && cargo clean
	cd frontend && rm -rf dist node_modules
	docker-compose down -v

deploy:
	./scripts/deploy.sh

deploy-dev:
	./scripts/deploy.sh dev

deploy-staging:
	./scripts/deploy.sh staging

deploy-prod:
	./scripts/deploy.sh prod

fmt:
	cd backend && cargo fmt
	cd frontend && npm run format

lint:
	cd backend && cargo clippy
	cd frontend && npm run lint

setup:
	./scripts/dev-setup.sh

logs-backend:
	docker-compose logs -f backend

logs-frontend:
	docker-compose logs -f frontend

shell-backend:
	docker-compose exec backend sh

shell-frontend:
	docker-compose exec frontend sh
