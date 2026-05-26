.PHONY: help dev build test test-e2e test-backend test-frontend clean deploy setup fmt lint helm-lint test-deploy-remote verify-features-remote

help:
	@echo "Ragnarok - Development Commands"
	@echo ""
	@echo "  make setup      - Run dev-setup script"
	@echo "  make dev        - Start development environment"
	@echo "  make build      - Build Docker images"
	@echo "  make test       - Run backend + frontend tests"
	@echo "  make test-e2e   - Run Playwright smoke tests"
	@echo "  make test-deploy-remote     - Local tests + remote deploy + API verify"
	@echo "  make verify-features-remote - Remote API smoke only (DEPLOY_HOST)"
	@echo "  make helm-lint  - Lint and template Helm chart"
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
	docker build -t ragnarok-backend:latest ./backend
	docker build -t ragnarok-frontend:latest ./frontend

test:
	@echo "Running backend tests..."
	cd backend && cargo test
	@echo "Running frontend tests..."
	cd frontend && npm test

test-backend:
	cd backend && cargo test

test-frontend:
	cd frontend && npm test

test-e2e:
	cd frontend && npm ci && npm run build
	cd e2e && npm ci && npx playwright install chromium
	cd frontend && npm run preview -- --host 127.0.0.1 --port 4173 &
	npx wait-on http://127.0.0.1:4173 --timeout 60000
	cd e2e && BASE_URL=http://127.0.0.1:4173 npm test

test-deploy-remote:
	./scripts/test-all-deploy-remote.sh

verify-features-remote:
	./scripts/verify-features-remote.sh

helm-lint:
	helm dependency update ./charts/ragnarok
	helm lint ./charts/ragnarok
	helm template ragnarok ./charts/ragnarok \
	  --set security.jwtSecret=ci-test \
	  --set postgresql.auth.password=ci-test \
	  --set backend.database.url="sqlite:///tmp/ragnarok.db" > /dev/null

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
