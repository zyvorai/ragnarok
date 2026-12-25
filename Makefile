.PHONY: help build test lint fmt helm-lint test-e2e

help:
	@echo "make build | test | lint | fmt | helm-lint | test-e2e"

build:
	cd backend && cargo build --locked
	cd frontend && npm ci && npm run build

test:
	cd backend && cargo test --locked
	cd frontend && npm test

lint:
	cd backend && cargo clippy --all-targets -- -D warnings
	cd frontend && npm run lint

fmt:
	cd backend && cargo fmt

helm-lint:
	helm lint ./charts/ragnarok
	helm lint ./charts/zyvor-confidential-kata

# Needs the built frontend served on http://127.0.0.1:3000 (or set BASE_URL).
test-e2e:
	cd e2e && npm ci && npx playwright install chromium && npm test
