.PHONY: help start stop restart rebuild logs logs-app status health setup build run dev test fmt check lint clean clean-all infra

help: ## Show this help
	@echo "🧠 BrainStack - Makefile Commands"
	@echo ""
	@echo "Quick Start:"
	@echo "  make start      - Setup and start all Docker services"
	@echo "  make stop       - Stop all services"
	@echo "  make logs       - View all logs"
	@echo ""
	@echo "Available commands:"
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'

# =============================================================================
# Setup & Start
# =============================================================================

setup: ## Setup config files and directories
	@echo "📁 Creating directories..."
	@mkdir -p config data assets
	@if [ ! -f config/config.json ]; then \
		if [ -f config/config.example.json ]; then \
			cp config/config.example.json config/config.json; \
			echo "✅ Created config/config.json from example"; \
		else \
			echo '{"database_url":"sqlite://data/brainstack.db","sources_config_path":"config/sources.json"}' > config/config.json; \
			echo "✅ Created config/config.json with defaults"; \
		fi \
	fi
	@if [ ! -f config/sources.json ]; then \
		if [ -f config/sources.example.json ]; then \
			cp config/sources.example.json config/sources.json; \
			echo "✅ Created config/sources.json from example"; \
		else \
			echo '{"sources":[]}' > config/sources.json; \
			echo "✅ Created config/sources.json with empty sources"; \
		fi \
	fi
	@echo "✅ Setup complete!"

start: setup ## Start all Docker services (recommended for first-time users)
	@echo "🐳 Starting BrainStack..."
	@echo ""
	@if ! command -v docker >/dev/null 2>&1; then \
		echo "❌ Docker is not installed. Please install Docker first."; \
		exit 1; \
	fi
	@if ! command -v docker-compose >/dev/null 2>&1; then \
		echo "❌ Docker Compose is not installed. Please install Docker Compose first."; \
		exit 1; \
	fi
	@docker-compose up -d
	@echo ""
	@echo "⏳ Waiting for services to start..."
	@sleep 5
	@echo ""
	@if curl -s http://localhost:3000 >/dev/null 2>&1; then \
		echo "✅ BrainStack is running!"; \
		echo ""; \
		echo "🌐 Application:    http://localhost:3000"; \
		echo "📊 Minio Console:  http://localhost:9001 (minioadmin/minioadmin)"; \
		echo "🔍 Qdrant UI:      http://localhost:6333/dashboard"; \
		echo ""; \
		echo "📝 View logs:      make logs"; \
		echo "🛑 Stop services:  make stop"; \
	else \
		echo "⚠️  Services started but application may still be initializing..."; \
		echo "Please wait a moment and check http://localhost:3000"; \
		echo ""; \
		echo "View logs with: make logs-app"; \
	fi

stop: ## Stop all Docker services
	@echo "🛑 Stopping all services..."
	@docker-compose down

restart: ## Restart all Docker services
	@echo "🔄 Restarting all services..."
	@docker-compose restart

rebuild: ## Rebuild and restart BrainStack app only
	@echo "🔨 Rebuilding BrainStack app..."
	@docker-compose up -d --build brainstack
	@echo "✅ BrainStack app rebuilt and restarted"

# =============================================================================
# Development
# =============================================================================

infra: setup ## Start infrastructure services only (for local Rust development)
	@echo "🐳 Starting infrastructure services only..."
	@docker-compose up -d postgres redis qdrant minio
	@echo "✅ Infrastructure ready!"
	@echo ""
	@echo "Run the app locally with: make run"

build: ## Build the Rust application
	@echo "🔨 Building Rust binary..."
	@cargo build --release
	@echo "✅ Build complete: target/release/brainstack"

run: ## Run the application locally (requires infrastructure)
	@echo "🚀 Running BrainStack locally..."
	@cargo run

dev: ## Run the application in development mode with auto-reload
	@echo "👨‍💻 Starting development mode with auto-reload..."
	@cargo watch -x run

test: ## Run tests
	@echo "🧪 Running tests..."
	@cargo test

fmt: ## Format code
	@echo "✨ Formatting code..."
	@cargo fmt

check: ## Run cargo check
	@echo "🔍 Running cargo check..."
	@cargo check

lint: ## Run clippy linter
	@echo "🔍 Running clippy..."
	@cargo clippy -- -D warnings

# =============================================================================
# Monitoring
# =============================================================================

logs: ## View all Docker logs
	@docker-compose logs -f

logs-app: ## View BrainStack app logs only
	@docker-compose logs -f brainstack

status: ## Show Docker service status
	@docker-compose ps

health: ## Check service health
	@echo "🏥 Checking service health..."
	@echo ""
	@echo "App (port 3000):"
	@if curl -s -o /dev/null http://localhost:3000; then \
		echo "  ✅ Healthy"; \
	else \
		echo "  ❌ Not responding"; \
	fi
	@echo ""
	@echo "PostgreSQL (port 5432):"
	@if docker-compose exec -T postgres pg_isready >/dev/null 2>&1; then \
		echo "  ✅ Healthy"; \
	else \
		echo "  ❌ Not responding"; \
	fi
	@echo ""
	@echo "Redis (port 6379):"
	@if docker-compose exec -T redis redis-cli ping >/dev/null 2>&1; then \
		echo "  ✅ Healthy"; \
	else \
		echo "  ❌ Not responding"; \
	fi
	@echo ""
	@echo "Qdrant (port 6333):"
	@if curl -s -o /dev/null http://localhost:6333; then \
		echo "  ✅ Healthy"; \
	else \
		echo "  ❌ Not responding"; \
	fi
	@echo ""
	@echo "Minio (port 9000):"
	@if curl -s -o /dev/null http://localhost:9000/minio/health/live; then \
		echo "  ✅ Healthy"; \
	else \
		echo "  ❌ Not responding"; \
	fi

# =============================================================================
# Cleanup
# =============================================================================

clean: ## Stop services and clean build artifacts
	@echo "🧹 Cleaning up..."
	@docker-compose down
	@cargo clean
	@echo "✅ Cleanup complete"

clean-all: ## Stop services, remove volumes, and clean build artifacts
	@echo "🧹 Full cleanup (including volumes)..."
	@docker-compose down -v
	@cargo clean
	@rm -rf target/
	@echo "✅ Full cleanup complete"
