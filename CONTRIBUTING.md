

# Contributing to Ragnarok

Thank you for your interest in contributing to Ragnarok! This document provides guidelines and instructions for contributing.

## Code of Conduct

Be respectful, inclusive, and professional in all interactions.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/your-username/ragnarok.git`
3. Create a branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Test thoroughly
6. Submit a pull request

## Development setup

See "Run from source" in [README.md](README.md). `backend/` is the Rust API,
`frontend/` the React console, `charts/` the Helm charts and `e2e/` the browser tests.

## Coding Standards

### Backend (Rust)

- Follow Rust standard formatting: `cargo fmt`
- Run clippy: `cargo clippy`
- Write tests for new features
- Use meaningful variable names
- Add documentation comments for public APIs

### Frontend (React/TypeScript)

- Use TypeScript for type safety
- Follow ESLint rules: `npm run lint`
- Format code: `npm run format`
- Use functional components with hooks
- Write meaningful prop types

## Testing

### Backend Tests

```bash
cd backend
cargo test
```

### Frontend Tests

```bash
cd frontend
npm test
```

### Browser tests

Build the frontend, serve `frontend/dist` on port 3000, then `make test-e2e`.

## Pull Request Process

1. **Create a focused PR**
   - One feature or bug fix per PR
   - Keep changes small and reviewable

2. **Write a clear description**
   - What does this PR do?
   - Why is this change needed?
   - How has it been tested?

3. **Ensure CI passes**
   - All tests must pass
   - Code must be formatted
   - No linting errors

4. **Request review**
   - Tag relevant maintainers
   - Respond to feedback promptly

5. **Update documentation**
   - Update README if needed
   - Add/update API docs
   - Update CHANGELOG.md

## Commit Messages

Follow conventional commits format:

```
<type>(<scope>): <subject>

<body>

<footer>
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting)
- `refactor`: Code refactoring
- `test`: Test changes
- `chore`: Build/tooling changes

Examples:
```
feat(backend): add a pod template

Adds a template for a Kata pod with a GPU limit.

Closes #123
```

```
fix(frontend): show the node of a pending pod
```

## Feature Requests

1. Check existing issues first
2. Create a detailed issue describing:
   - The problem you're solving
   - Proposed solution
   - Alternatives considered
   - Implementation notes (if any)

## Bug Reports

Include:
- Ragnarok version
- Kubernetes version
- Kata Containers version
- Steps to reproduce
- Expected behavior
- Actual behavior
- Logs/screenshots

## Documentation

- Update README.md for user-facing changes
- Add inline comments for complex logic
- State what is not checked

## Release Process

1. Update version in:
   - `backend/Cargo.toml`
   - `frontend/package.json`
   - `README.md`

2. Update CHANGELOG.md

3. Create release tag:
   ```bash
   git tag -a v0.3.0 -m "Release v0.3.0"
   git push origin v0.3.0
   ```

4. GitHub Actions will build and publish images

## Community

- GitHub Discussions for questions
- GitHub Issues for bugs and features
- Pull Requests for contributions

## License

By contributing, you agree that your contributions will be licensed under Apache License 2.0.

## Questions?

Feel free to ask questions in GitHub Discussions or open an issue!

Thank you for contributing to Ragnarok!
