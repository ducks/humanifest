.DEFAULT_GOAL := help
CARGO := cargo
MANIFEST := --manifest-path cli/Cargo.toml
.PHONY: help build test clippy fmt fmt-check lint validate clean install release publish install-hooks
help:
	@echo "Humanifest: build test lint validate install release (local only)"
build:
	$(CARGO) build $(MANIFEST) --locked --release
test:
	$(CARGO) test $(MANIFEST) --locked --all-targets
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
# Local verification only. Versioning, remote rename and publication require review.
release: lint build
	$(CARGO) package $(MANIFEST) --locked --allow-dirty
publish:
	@test "$(CONFIRM_PUBLISH)" = humanifest || (echo "Review docs/DEVELOPMENT.md; set CONFIRM_PUBLISH=humanifest for an authorized publication"; exit 1)
	$(CARGO) publish $(MANIFEST) --locked
install-hooks:
	@test ! -e .git/hooks/pre-push || (echo "Existing pre-push hook retained"; exit 1)
	@mkdir -p .git/hooks
	@printf '#!/usr/bin/env bash\nset -e\nexec make lint\n' > .git/hooks/pre-push
	@chmod +x .git/hooks/pre-push
