# Contributing to Bermuda DB

Thank you for your interest in contributing to Bermuda DB! We welcome contributions from developers of all skill levels and backgrounds. This guide will help you get started with contributing to our revolutionary document database.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Contributing Guidelines](#contributing-guidelines)
- [Pull Request Process](#pull-request-process)
- [Issue Guidelines](#issue-guidelines)
- [Development Workflow](#development-workflow)
- [Testing](#testing)
- [Documentation](#documentation)
- [Community](#community)

## Code of Conduct

This project and everyone participating in it is governed by our [Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code. Please report unacceptable behavior to [conduct@bermuda-family.com](mailto:conduct@bermuda-family.com).

### Our Pledge

We pledge to make participation in our project a harassment-free experience for everyone, regardless of:
- Age, body size, disability, ethnicity, gender identity and expression
- Level of experience, education, socio-economic status
- Nationality, personal appearance, race, religion
- Sexual identity and orientation

## Getting Started

### Ways to Contribute

- **Code Contributions**: Bug fixes, new features, performance improvements
- **Documentation**: Improve existing docs, write tutorials, create examples
- **Testing**: Write tests, report bugs, improve test coverage
- **Community**: Help others in discussions, answer questions, provide support
- **Design**: UI/UX improvements, logo design, marketing materials
- **Translation**: Internationalization and localization efforts

### First Contribution Ideas

Looking for your first contribution? Start with issues labeled:
- `good first issue` - Small, self-contained tasks perfect for newcomers
- `help wanted` - Issues where we need community help
- `documentation` - Improve or create documentation
- `bug` - Fix reported bugs
- `enhancement` - Small feature improvements

## Development Setup

### Prerequisites

- **Rust**: 1.70.0 or later
- **Node.js**: 18.0 or later (for web UI development)
- **Git**: Latest stable version
- **Docker**: For containerized development (optional)

### Setting up the Development Environment

1. **Fork and Clone the Repository**
   ```bash
   # Fork the repository on GitHub, then:
   git clone https://github.com/YOUR_USERNAME/bermuda-db.git
   cd bermuda-db
   
   # Add upstream remote
   git remote add upstream https://github.com/bermuda-family/bermuda-db.git
   ```

2. **Install Dependencies**
   ```bash
   # Install Rust dependencies
   cargo build
   
   # Install Node.js dependencies for web UI
   cd webui
   npm install
   cd ..
   ```

3. **Set up Development Configuration**
   ```bash
   # Copy example configuration
   cp config/development.toml.example config/development.toml
   
   # Edit configuration as needed
   nano config/development.toml
   ```

4. **Run Tests**
   ```bash
   # Run all tests
   cargo test
   
   # Run with coverage
   cargo tarpaulin --out Html
   ```

5. **Start Development Server**
   ```bash
   # Start the database server
   cargo run -- --config config/development.toml
   
   # In another terminal, start the web UI development server
   cd webui
   npm run dev
   ```

### Development Tools

We recommend using these tools for development:

- **IDE**: VS Code with Rust-analyzer extension
- **Debugging**: Use `cargo run` with `RUST_LOG=debug`
- **Profiling**: `cargo flamegraph` for performance profiling
- **Formatting**: `cargo fmt` (run before commits)
- **Linting**: `cargo clippy` (fix warnings before submitting)

## Contributing Guidelines

### General Guidelines

1. **Follow Rust Best Practices**
   - Use `cargo fmt` for consistent formatting
   - Address all `cargo clippy` warnings
   - Write comprehensive documentation for public APIs
   - Follow Rust naming conventions

2. **Write Clear Commit Messages**
   ```
   feat(bql): add support for window functions
   
   - Implement ROW_NUMBER(), RANK(), and DENSE_RANK()
   - Add OVER clause parsing to BQL grammar
   - Include comprehensive tests for all functions
   - Update documentation with examples
   
   Closes #123
   ```

3. **Keep Pull Requests Focused**
   - One feature or fix per PR
   - Keep changes small and reviewable
   - Include relevant tests and documentation
   - Update CHANGELOG.md if applicable

4. **Maintain Backward Compatibility**
   - Don't break existing APIs without major version bump
   - Provide migration paths for breaking changes
   - Deprecate features before removing them
   - Document all breaking changes

### Code Style

#### Rust Code Style
```rust
// Good: Clear, documented function with error handling
/// Executes a BQL query and returns the results.
/// 
/// # Arguments
/// * `query` - The BQL query string to execute
/// * `parameters` - Optional query parameters
/// 
/// # Errors
/// Returns `BQLError` if the query is invalid or execution fails
pub async fn execute_query(
    &self, 
    query: &str, 
    parameters: Option<HashMap<String, Value>>
) -> Result<QueryResult, BQLError> {
    // Validate input
    if query.trim().is_empty() {
        return Err(BQLError::InvalidQuery("Query cannot be empty".to_string()));
    }
    
    // Parse and execute
    let parsed = self.parser.parse(query)?;
    let result = self.executor.execute(parsed, parameters).await?;
    
    Ok(result)
}
```

#### BQL Style
```bql
-- Good: Clear, readable query with proper formatting
SELECT 
    u.name as customer_name,
    u.email,
    COUNT(o._id) as order_count,
    SUM(o.total) as total_spent
FROM users u
LEFT JOIN orders o ON u._id = o.user_id
WHERE u.created_at >= DATE_SUB(NOW(), INTERVAL 1 YEAR)
GROUP BY u._id, u.name, u.email
HAVING COUNT(o._id) > 0
ORDER BY total_spent DESC
LIMIT 100;
```

#### Documentation Style
- Use clear, concise language
- Provide practical examples
- Include code snippets with expected output
- Link to related documentation sections
- Keep examples up-to-date

## Pull Request Process

### Before Submitting

1. **Ensure Code Quality**
   ```bash
   # Format code
   cargo fmt
   
   # Check for issues
   cargo clippy -- -D warnings
   
   # Run all tests
   cargo test
   
   # Check documentation
   cargo doc --no-deps
   ```

2. **Update Documentation**
   - Update relevant documentation files
   - Add docstring comments for new public APIs
   - Include examples in documentation
   - Update CHANGELOG.md

3. **Test Your Changes**
   - Add unit tests for new functionality
   - Add integration tests where appropriate
   - Ensure all existing tests pass
   - Test manually in development environment

### Submitting the PR

1. **Create Feature Branch**
   ```bash
   git checkout -b feature/your-feature-name
   # or
   git checkout -b fix/bug-description
   ```

2. **Commit Your Changes**
   ```bash
   git add .
   git commit -m "feat(core): add your feature description"
   ```

3. **Push and Create PR**
   ```bash
   git push origin feature/your-feature-name
   ```
   Then create a pull request on GitHub.

### PR Template

When creating a PR, please include:

```markdown
## Description
Brief description of the changes and motivation.

## Type of Change
- [ ] Bug fix (non-breaking change which fixes an issue)
- [ ] New feature (non-breaking change which adds functionality)  
- [ ] Breaking change (fix or feature that would cause existing functionality to not work as expected)
- [ ] Documentation update

## Testing
- [ ] Unit tests pass locally
- [ ] Integration tests pass locally
- [ ] Manual testing completed
- [ ] New tests added for new functionality

## Checklist
- [ ] Code follows project style guidelines
- [ ] Self-review completed
- [ ] Code is commented where necessary
- [ ] Documentation updated
- [ ] CHANGELOG.md updated (if applicable)

## Related Issues
Fixes #123
Relates to #456
```

### Review Process

1. **Automated Checks**: CI will run tests, linting, and security checks
2. **Code Review**: Maintainers will review your code for:
   - Correctness and functionality
   - Code quality and style
   - Performance implications
   - Security considerations
   - Documentation completeness

3. **Feedback Integration**: Address review feedback by:
   - Making requested changes
   - Explaining design decisions
   - Asking questions if unclear

4. **Approval and Merge**: Once approved, a maintainer will merge your PR

## Issue Guidelines

### Reporting Bugs

Use the bug report template and include:

- **Clear Description**: What happened vs. what you expected
- **Reproduction Steps**: Detailed steps to reproduce the issue
- **Environment**: OS, Rust version, Bermuda DB version
- **Logs**: Relevant error messages and logs
- **Minimal Example**: Smallest possible code example

### Feature Requests

Use the feature request template and include:

- **Problem Description**: What problem does this solve?
- **Proposed Solution**: How should it work?
- **Alternatives**: What other solutions did you consider?
- **Use Cases**: Real-world examples of usage
- **Impact**: Who would benefit from this feature?

### Issue Labels

- `bug` - Something isn't working correctly
- `enhancement` - New feature or improvement
- `documentation` - Documentation needs improvement
- `good first issue` - Good for newcomers
- `help wanted` - Extra attention is needed
- `question` - Further information is requested
- `wontfix` - This will not be worked on

## Development Workflow

### Branching Strategy

- `main` - Stable, production-ready code
- `develop` - Integration branch for features
- `feature/*` - New features and enhancements
- `fix/*` - Bug fixes
- `release/*` - Release preparation
- `hotfix/*` - Critical fixes for production

### Release Process

1. **Feature Freeze**: No new features in release branch
2. **Testing**: Comprehensive testing and bug fixes
3. **Documentation**: Update all documentation
4. **Release Notes**: Update CHANGELOG.md
5. **Tagging**: Create release tag and GitHub release
6. **Distribution**: Build and publish installers

### Versioning

We follow [Semantic Versioning](https://semver.org/):
- `MAJOR.MINOR.PATCH` (e.g., 1.2.3)
- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes (backward compatible)

## Testing

### Test Categories

1. **Unit Tests**: Test individual functions and methods
   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;
       
       #[test]
       fn test_parse_select_query() {
           let query = "SELECT name FROM users";
           let result = parse_bql(query);
           assert!(result.is_ok());
       }
   }
   ```

2. **Integration Tests**: Test component interactions
   ```rust
   #[tokio::test]
   async fn test_full_query_execution() {
       let db = setup_test_db().await;
       let result = db.execute("SELECT * FROM users").await;
       assert!(result.is_ok());
   }
   ```

3. **Performance Tests**: Benchmark critical operations
   ```rust
   #[bench]
   fn bench_query_execution(b: &mut Bencher) {
       b.iter(|| {
           // Query execution benchmark
       });
   }
   ```

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run with output
cargo test -- --nocapture

# Run integration tests only
cargo test --test integration_tests

# Run with coverage
cargo tarpaulin --out Html
```

### Test Guidelines

- Write tests for all new functionality
- Maintain high test coverage (>90%)
- Use descriptive test names
- Include edge cases and error conditions
- Mock external dependencies
- Clean up test data and resources

## Documentation

### Documentation Types

1. **Code Documentation**: Rust doc comments
2. **API Documentation**: REST API reference
3. **User Guides**: How-to guides and tutorials
4. **Reference**: Language and configuration reference
5. **Examples**: Practical code examples

### Writing Good Documentation

- **Start with the User**: What do they need to accomplish?
- **Be Specific**: Include exact commands and expected output
- **Use Examples**: Show, don't just tell
- **Keep Updated**: Update docs with code changes
- **Test Examples**: Ensure all examples work

### Building Documentation

```bash
# Build Rust documentation
cargo doc --no-deps --open

# Serve documentation locally
python -m http.server 8000 -d target/doc
```

## Community

### Communication Channels

- **GitHub Discussions**: General questions and discussions
- **Discord**: Real-time chat and community support
- **GitHub Issues**: Bug reports and feature requests
- **Email**: [community@bermuda-family.com](mailto:community@bermuda-family.com)

### Community Guidelines

- **Be Respectful**: Treat everyone with kindness and respect
- **Be Helpful**: Share knowledge and help others learn
- **Be Patient**: Remember that everyone has different experience levels
- **Search First**: Check existing issues and discussions before posting
- **Stay On Topic**: Keep discussions relevant to Bermuda DB

### Recognition

We recognize contributors through:
- **Contributors Section**: Listed in README and documentation
- **Release Notes**: Credited in changelog
- **Community Spotlights**: Featured contributions in announcements
- **Swag**: Bermuda DB stickers and t-shirts for regular contributors

## Getting Help

If you need help with contributing:

1. **Check Documentation**: Read the guides and examples
2. **Search Issues**: Look for similar questions or problems
3. **Ask Questions**: Use GitHub Discussions or Discord
4. **Join Community Calls**: Monthly contributor meetings

## Recognition and Thanks

We appreciate all contributions, big and small! Every contribution helps make Bermuda DB better for everyone. Contributors are recognized in:

- [CONTRIBUTORS.md](CONTRIBUTORS.md) file
- Release notes and announcements  
- GitHub contributors page
- Community highlights

---

Thank you for contributing to Bermuda DB! Together, we're building the future of document databases.

*Happy coding! 🚀*