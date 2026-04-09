# KubeVM Studio Backend - Makefile
# Simplifies common development and deployment tasks

.PHONY: help setup build test run clean docker-build docker-run k8s-deploy lint format check release install

# Default target
.DEFAULT_GOAL := help

# Variables
BINARY_NAME := kubevm-studio-backend
VERSION ?= 1.0.0
DOCKER_IMAGE := kubevm-studio
DOCKER_TAG ?= latest
NAMESPACE := kubevm-studio

# Colors for output
BLUE := \033[0;34m
GREEN := \033[0;32m
YELLOW := \033[1;33m
RED := \033[0;31m
NC := \033[0m # No Color

##@ Help

help: ## Display this help message
	@echo "$(BLUE)KubeVM Studio Backend - Available Commands$(NC)"
	@echo ""
	@awk 'BEGIN {FS = ":.*##"; printf ""} /^[a-zA-Z_-]+:.*?##/ { printf "  $(GREEN)%-15s$(NC) %s\n", $$1, $$2 } /^##@/ { printf "\n$(YELLOW)%s$(NC)\n", substr($$0, 5) } ' $(MAKEFILE_LIST)
	@echo ""

##@ Development

setup: ## Set up development environment
	@echo "$(BLUE)Setting up development environment...$(NC)"
	@./scripts/setup-dev.sh

build: ## Build debug binary
	@echo "$(BLUE)Building debug binary...$(NC)"
	@cargo build
	@echo "$(GREEN)✓ Debug build complete$(NC)"

build-release: ## Build optimized release binary
	@echo "$(BLUE)Building release binary...$(NC)"
	@cargo build --release
	@echo "$(GREEN)✓ Release build complete: target/release/$(BINARY_NAME)$(NC)"

run: ## Run the application in development mode
	@echo "$(BLUE)Running application...$(NC)"
	@cargo run

run-release: build-release ## Run the release binary
	@echo "$(BLUE)Running release binary...$(NC)"
	@./target/release/$(BINARY_NAME)

watch: ## Run with auto-reload on file changes (requires cargo-watch)
	@echo "$(BLUE)Running with auto-reload...$(NC)"
	@cargo watch -x run

##@ Testing & Quality

test: ## Run all tests
	@echo "$(BLUE)Running tests...$(NC)"
	@cargo test
	@echo "$(GREEN)✓ Tests passed$(NC)"

test-verbose: ## Run tests with verbose output
	@echo "$(BLUE)Running tests (verbose)...$(NC)"
	@cargo test -- --nocapture

test-api: ## Run API integration tests
	@echo "$(BLUE)Running API tests...$(NC)"
	@./scripts/test-api.sh

check: ## Check code for errors without building
	@echo "$(BLUE)Checking code...$(NC)"
	@cargo check
	@echo "$(GREEN)✓ Check complete$(NC)"

lint: ## Run linter (clippy)
	@echo "$(BLUE)Running linter...$(NC)"
	@cargo clippy -- -D warnings
	@echo "$(GREEN)✓ Lint complete$(NC)"

format: ## Format code
	@echo "$(BLUE)Formatting code...$(NC)"
	@cargo fmt
	@echo "$(GREEN)✓ Format complete$(NC)"

format-check: ## Check code formatting
	@echo "$(BLUE)Checking code formatting...$(NC)"
	@cargo fmt -- --check

audit: ## Run security audit
	@echo "$(BLUE)Running security audit...$(NC)"
	@cargo audit || echo "$(YELLOW)⚠ Install cargo-audit: cargo install cargo-audit$(NC)"

##@ Docker

docker-build: ## Build Docker image
	@echo "$(BLUE)Building Docker image...$(NC)"
	@./scripts/build-docker.sh
	@echo "$(GREEN)✓ Docker image built: $(DOCKER_IMAGE):$(DOCKER_TAG)$(NC)"

docker-run: ## Run Docker container
	@echo "$(BLUE)Running Docker container...$(NC)"
	@docker run -p 8080:8080 \
		-e JWT_SECRET=$${JWT_SECRET:?Set JWT_SECRET env var} \
		-v $(HOME)/.kube/config:/root/.kube/config:ro \
		$(DOCKER_IMAGE):$(DOCKER_TAG)

docker-compose-up: ## Start services with docker-compose
	@echo "$(BLUE)Starting docker-compose services...$(NC)"
	@docker-compose up -d
	@echo "$(GREEN)✓ Services started$(NC)"

docker-compose-down: ## Stop docker-compose services
	@echo "$(BLUE)Stopping docker-compose services...$(NC)"
	@docker-compose down
	@echo "$(GREEN)✓ Services stopped$(NC)"

docker-compose-logs: ## View docker-compose logs
	@docker-compose logs -f

##@ Kubernetes

k8s-deploy: ## Deploy to Kubernetes
	@echo "$(BLUE)Deploying to Kubernetes...$(NC)"
	@./scripts/deploy-k8s.sh
	@echo "$(GREEN)✓ Deployed to namespace: $(NAMESPACE)$(NC)"

k8s-status: ## Check Kubernetes deployment status
	@echo "$(BLUE)Checking deployment status...$(NC)"
	@kubectl -n $(NAMESPACE) get pods
	@kubectl -n $(NAMESPACE) get svc

k8s-logs: ## View Kubernetes logs
	@echo "$(BLUE)Streaming logs...$(NC)"
	@kubectl -n $(NAMESPACE) logs -f -l app=kubevm-studio

k8s-port-forward: ## Port-forward service to localhost
	@echo "$(BLUE)Port-forwarding to localhost:8080...$(NC)"
	@kubectl -n $(NAMESPACE) port-forward svc/kubevm-studio-backend 8080:8080

k8s-delete: ## Delete Kubernetes deployment
	@echo "$(RED)Deleting Kubernetes deployment...$(NC)"
	@kubectl delete namespace $(NAMESPACE)
	@echo "$(GREEN)✓ Deployment deleted$(NC)"

k8s-restart: ## Restart Kubernetes deployment
	@echo "$(BLUE)Restarting deployment...$(NC)"
	@kubectl -n $(NAMESPACE) rollout restart deployment/kubevm-studio-backend
	@kubectl -n $(NAMESPACE) rollout status deployment/kubevm-studio-backend

##@ Release

release: clean build-release test ## Build release version with tests
	@echo "$(GREEN)✓ Release build complete$(NC)"
	@ls -lh target/release/$(BINARY_NAME)

install: build-release ## Install binary to /usr/local/bin (requires sudo)
	@echo "$(BLUE)Installing to /usr/local/bin (requires sudo)...$(NC)"
	@sudo cp target/release/$(BINARY_NAME) /usr/local/bin/
	@sudo chmod +x /usr/local/bin/$(BINARY_NAME)
	@echo "$(GREEN)✓ Installed: /usr/local/bin/$(BINARY_NAME)$(NC)"

package: build-release ## Create release package
	@echo "$(BLUE)Creating release package...$(NC)"
	@mkdir -p dist
	@cp target/release/$(BINARY_NAME) dist/
	@cp README.md dist/
	@cp CHANGELOG.md dist/
	@tar -czf dist/$(BINARY_NAME)-$(VERSION)-linux-x64.tar.gz -C dist $(BINARY_NAME) README.md CHANGELOG.md
	@echo "$(GREEN)✓ Package created: dist/$(BINARY_NAME)-$(VERSION)-linux-x64.tar.gz$(NC)"

##@ Maintenance

clean: ## Clean build artifacts
	@echo "$(BLUE)Cleaning build artifacts...$(NC)"
	@cargo clean
	@rm -rf dist/
	@echo "$(GREEN)✓ Clean complete$(NC)"

clean-all: clean ## Clean all artifacts including Docker images
	@echo "$(BLUE)Cleaning Docker images...$(NC)"
	@docker rmi $(DOCKER_IMAGE):$(DOCKER_TAG) 2>/dev/null || true
	@echo "$(GREEN)✓ All clean$(NC)"

update-deps: ## Update dependencies
	@echo "$(BLUE)Updating dependencies...$(NC)"
	@cargo update
	@echo "$(GREEN)✓ Dependencies updated$(NC)"

outdated: ## Check for outdated dependencies
	@echo "$(BLUE)Checking for outdated dependencies...$(NC)"
	@cargo outdated || echo "$(YELLOW)⚠ Install cargo-outdated: cargo install cargo-outdated$(NC)"

##@ Documentation

docs: ## Generate and open documentation
	@echo "$(BLUE)Generating documentation...$(NC)"
	@cargo doc --open

docs-build: ## Build documentation
	@echo "$(BLUE)Building documentation...$(NC)"
	@cargo doc --no-deps

##@ Quick Commands

dev: ## Quick development start (setup + run)
	@make setup
	@make run

prod: ## Quick production build and run
	@make build-release
	@make run-release

all: format lint test build-release ## Run all checks and build

verify: format-check lint test ## Verify code quality (CI-friendly)
	@echo "$(GREEN)✓ All checks passed$(NC)"

##@ Utility

health: ## Check if service is running
	@echo "$(BLUE)Checking service health...$(NC)"
	@curl -f http://localhost:8080/health || echo "$(RED)✗ Service not running$(NC)"

version: ## Display version information
	@echo "$(BLUE)KubeVM Studio Backend$(NC)"
	@echo "Version: $(VERSION)"
	@echo "Binary: $(BINARY_NAME)"
	@echo "Docker Image: $(DOCKER_IMAGE):$(DOCKER_TAG)"

env: ## Display environment information
	@echo "$(BLUE)Environment Information:$(NC)"
	@echo "Rust: $$(rustc --version)"
	@echo "Cargo: $$(cargo --version)"
	@echo "Docker: $$(docker --version 2>/dev/null || echo 'Not installed')"
	@echo "kubectl: $$(kubectl version --client --short 2>/dev/null || echo 'Not installed')"
