.DEFAULT_GOAL := help
CARGO := cargo
MANIFEST := --manifest-path cli/Cargo.toml
.PHONY: help build test clippy fmt fmt-check lint validate clean install release-check release publish version-bump install-hooks site-preview site-build
help:
	@echo "Humanifest: build test lint validate install site-preview"
	@echo "make version-bump [VERSION=YYYYMMDD.0.N] - prepare a version (no commit)"
	@echo "make release-check - checks, release build and local package verification"
	@echo "make release - check a clean checkout and PUBLISH to crates.io"
build:
	$(CARGO) build $(MANIFEST) --locked --release
test:
	$(CARGO) test $(MANIFEST) --locked --all-targets
	python3 -m unittest discover -s scripts -p 'test_*.py'
clippy:
	$(CARGO) clippy $(MANIFEST) --locked --all-targets -- -D warnings
fmt:
	$(CARGO) fmt $(MANIFEST)
fmt-check:
	$(CARGO) fmt $(MANIFEST) -- --check
validate:
	python3 scripts/validate.py
lint: fmt-check clippy test validate
clean:
	$(CARGO) clean $(MANIFEST)
install:
	$(CARGO) install --path cli --locked
# Dry run: never uploads, tags, commits, pushes, or changes the package version.
release-check: lint build
	$(CARGO) package $(MANIFEST) --locked --allow-dirty --offline
# Deliberate publication. Fail before checks/upload if any file is uncommitted.
release:
	@test -z "$$(git status --porcelain)" || (echo "Commit or stash changes before release; use make release-check for a dry run"; exit 1)
	$(MAKE) release-check
	$(CARGO) publish $(MANIFEST) --locked --registry crates-io
publish: release
version-bump:
	python3 scripts/bump-version.py $(if $(VERSION),--version '$(VERSION)',)
install-hooks:
	@test ! -e .git/hooks/pre-push || (echo "Existing pre-push hook retained"; exit 1)
	@mkdir -p .git/hooks
	@printf '#!/usr/bin/env bash\nset -e\nexec make lint\n' > .git/hooks/pre-push
	@chmod +x .git/hooks/pre-push
site-build:
	python3 scripts/build_site.py
site-preview: site-build
	python3 -m http.server 8094 --bind 127.0.0.1 --directory site
