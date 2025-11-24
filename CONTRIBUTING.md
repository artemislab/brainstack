# Contributing to BrainStack

Thank you for your interest in contributing to BrainStack! This document provides guidelines and instructions for contributing.

## Development Setup

1. **Prerequisites**
   - Rust 1.91.1 or later
   - Docker and Docker Compose
   - A code editor (VS Code, IntelliJ, etc.)

2. **Clone and Setup**
   ```bash
   git clone <repository-url>
   cd ragaas
   make setup
   ```

3. **Local Development**
   ```bash
   # Start infrastructure services
   docker-compose up -d postgres redis qdrant minio

   # Run the app locally
   cargo run
   ```

## Project Structure

- `src/` - Rust source code
  - `routes/` - HTTP route handlers
  - `services/` - Business logic (RAG, LLM, storage)
  - `models.rs` - Data models
  - `state.rs` - Application state management
- `templates/` - Askama HTML templates (HTMX)
- `config/` - Configuration files
- `docker-compose.yml` - Infrastructure setup

## Code Style

- Follow Rust standard formatting: `cargo fmt`
- Run clippy before committing: `cargo clippy`
- Add tests for new functionality
- Keep functions focused and modular

## Making Changes

1. **Create a branch**
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Make your changes**
   - Write clean, documented code
   - Add tests where appropriate
   - Update documentation if needed

3. **Test your changes**
   ```bash
   cargo test
   cargo fmt --check
   cargo clippy
   ```

4. **Commit**
   ```bash
   git add .
   git commit -m "feat: add your feature description"
   ```

   Follow conventional commits:
   - `feat:` - New feature
   - `fix:` - Bug fix
   - `docs:` - Documentation changes
   - `refactor:` - Code refactoring
   - `test:` - Adding tests
   - `chore:` - Maintenance tasks

5. **Push and create PR**
   ```bash
   git push origin feature/your-feature-name
   ```

## Areas for Contribution

### High Priority
- [ ] Implement actual vector search with embeddings
- [ ] Add real LLM provider integrations (OpenAI, Claude, Ollama)
- [ ] Document parsers (PDF, DOCX, audio transcription)
- [ ] Database persistence layer with migrations
- [ ] Authentication and session management

### Medium Priority
- [ ] Improved error handling and user feedback
- [ ] Rate limiting for API endpoints
- [ ] Caching layer with Redis
- [ ] File upload with size limits and validation
- [ ] Webhook support for external integrations

### Nice to Have
- [ ] Multi-tenancy support
- [ ] RBAC (Role-Based Access Control)
- [ ] Audit logging
- [ ] Metrics and monitoring endpoints
- [ ] WebSocket support for real-time updates

## Testing

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run with output
cargo test -- --nocapture
```

## Documentation

- Update README.md for user-facing changes
- Add inline documentation for complex functions
- Update API documentation if adding/changing endpoints

## Questions?

Feel free to open an issue for:
- Bug reports
- Feature requests
- Questions about the codebase
- Discussion about architecture

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
