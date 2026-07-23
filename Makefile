.PHONY: help version-bump release publish build test clean clippy fmt fmt-check lint install-hooks

# Auto-generate version from today's date with auto-incrementing patch
# Format: YYYYMMDD.0.X where X increments if releasing multiple times per day
define get_next_version
$(shell \
	TODAY=$$(date +%Y%m%d); \
	LATEST=$$(git tag -l "v$$TODAY.*" 2>/dev/null | sort -V | tail -1); \
	if [ -z "$$LATEST" ]; then \
		echo "$$TODAY.0.0"; \
	else \
		PATCH=$$(echo "$$LATEST" | sed 's/.*\.0\.\([0-9]*\)/\1/'); \
		echo "$$TODAY.0.$$((PATCH + 1))"; \
	fi \
)
endef

VERSION := $(get_next_version)

help:
	@echo "whoami-cli Makefile"
	@echo ""
	@echo "Usage:"
	@echo "  make release                       - Auto-version, release to GitHub, and publish to crates.io (recommended)"
	@echo "  make release VERSION=20260329.0.0  - Release with specific version"
	@echo "  make build                         - Build release binary"
	@echo "  make test                          - Run tests"
	@echo "  make clippy                        - Run clippy"
	@echo "  make clean                         - Clean build artifacts"
	@echo ""
	@echo "Next version will be: $(VERSION)"

# Bump version in Cargo.toml and commit on a branch
version-bump:
	@echo "Next version: $(VERSION)"
	@echo "Creating release branch for version $(VERSION)..."
	@git checkout -b release/v$(VERSION)
	@echo "Bumping version to $(VERSION)..."
	@sed -i 's/^version = .*/version = "$(VERSION)"/' cli/Cargo.toml
	@echo "Updating Cargo.lock..."
	@cd cli && cargo check --quiet 2>/dev/null || true
	@git add cli/Cargo.toml cli/Cargo.lock
	@git diff --staged --quiet || git commit -m "chore: bump version to $(VERSION)"
	@echo ""
	@echo "Created branch release/v$(VERSION)"
	@echo "Version bumped to $(VERSION)"
	@if git diff --staged --quiet; then echo "No version change needed"; else echo "Commit created"; fi

# Merge to main, tag, push, and publish to crates.io
release: version-bump
	@echo "Merging into main..."
	@git checkout main
	@git merge --no-ff release/v$(VERSION)
	@echo "Creating tag v$(VERSION) on main..."
	@git tag -a v$(VERSION) -m "Release v$(VERSION)"
	@echo "Pushing to origin..."
	@git push origin main
	@git push origin v$(VERSION)
	@echo ""
	@echo "Merged release/v$(VERSION) into main"
	@echo "Created tag v$(VERSION) on main"
	@echo "Pushed main and tag v$(VERSION)"
	@echo "GitHub Actions will build release binaries"
	@echo ""
	@echo "Publishing to crates.io..."
	@cd cli && cargo publish
	@echo ""
	@echo "Published to crates.io!"
	@echo "View at: https://crates.io/crates/whoami-cli"

# Publish to crates.io (standalone)
publish:
	@echo "Publishing to crates.io..."
	@cd cli && cargo publish
	@echo ""
	@echo "Published to crates.io!"
	@echo "View at: https://crates.io/crates/whoami-cli"

# Build release binary
build:
	cd cli && cargo build --release

# Run tests
test:
	cd cli && cargo test

# Run clippy
clippy:
	cd cli && cargo clippy -- -D warnings

# Clean build artifacts
clean:
	cd cli && cargo clean

# Run rustfmt to format the code
fmt:
	cd cli && cargo fmt

# Check that rustfmt is satisfied without modifying files (mirrors CI)
fmt-check:
	cd cli && cargo fmt -- --check

# Run all the checks CI runs, in order. Cheap to run locally before pushing.
lint: fmt-check
	cd cli && cargo clippy -- -D warnings
	cd cli && cargo test

# Install a pre-push hook that runs `make lint` before any push, so CI
# failures from formatting / clippy / tests are caught locally.
install-hooks:
	@mkdir -p .git/hooks
	@printf '#!/usr/bin/env bash\nset -e\nexec make lint\n' > .git/hooks/pre-push
	@chmod +x .git/hooks/pre-push
	@echo "Installed pre-push hook -> make lint"
