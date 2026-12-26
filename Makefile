PROJECT_NAME := $(shell sed -n 's/^project_name:[[:space:]]*//p' IDEA.md | head -n1 | tr -d '[:space:]')
PROJECT_ORG := $(shell sed -n 's/^project_org:[[:space:]]*//p' IDEA.md | head -n1 | tr -d '[:space:]')
INTERNAL_NAME := $(shell sed -n 's/^internal_name:[[:space:]]*//p' IDEA.md | head -n1 | tr -d '[:space:]')
INTERNAL_ORG := $(shell sed -n 's/^internal_org:[[:space:]]*//p' IDEA.md | head -n1 | tr -d '[:space:]')
TMP_ROOT ?= $(if $(TMPDIR),$(TMPDIR),$(HOME)/.local/tmp)
PROJECT_TMP_DIR ?= $(TMP_ROOT)/$(PROJECT_ORG)/$(INTERNAL_NAME)
CARGO_CACHE ?= $(PROJECT_TMP_DIR)/rust/cargo
CARGO_TARGET ?= $(PROJECT_TMP_DIR)/rust/target
SCCACHE_CACHE ?= $(PROJECT_TMP_DIR)/rust/sccache
BINDIR = $(PROJECT_TMP_DIR)/rust/bin
RELDIR = $(PROJECT_TMP_DIR)/rust/release
TARGET ?= x86_64-unknown-linux-musl
RELEASE_PLATFORM = $(if $(findstring linux,$(TARGET)),linux,$(if $(findstring windows,$(TARGET)),windows,$(if $(findstring apple-darwin,$(TARGET)),darwin,$(if $(findstring freebsd,$(TARGET)),freebsd,$(if $(findstring netbsd,$(TARGET)),netbsd,$(if $(findstring openbsd,$(TARGET)),openbsd,unknown))))))
RELEASE_ARCH = $(if $(findstring x86_64,$(TARGET)),amd64,$(if $(findstring aarch64,$(TARGET)),arm64,$(if $(findstring i686,$(TARGET)),386,$(if $(findstring armv7,$(TARGET)),arm,unknown))))
RELEASE_EXT = $(if $(findstring windows,$(TARGET)),.exe,)
VERSION ?= $(shell v=; [ -r release.txt ] && v=$$(tr -d '[:space:]' < release.txt); if [ -n "$$v" ]; then echo "$$v"; else git rev-parse --short=7 HEAD 2>/dev/null || echo devel; fi)
COMMIT_ID := $(shell git rev-parse --short=7 HEAD 2>/dev/null || echo N/A)
BUILD_EPOCH := $(shell date -u +%s)
DOCKER_MEM ?= 8g
DOCKER_CPUS ?= 2
DOCKER_CPU_SHARES ?= 256
DOCKER_TIMEOUT ?= 3600

CARGO_DOCKER := timeout -k 30 $(DOCKER_TIMEOUT) docker run --rm --no-healthcheck \
	--name $(PROJECT_NAME)-$$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n' | cut -c1-8) \
	--memory=$(DOCKER_MEM) --cpus=$(DOCKER_CPUS) --cpu-shares=$(DOCKER_CPU_SHARES) \
	-e CARGO_HOME=/usr/local/share/cargo -e CARGO_TARGET_DIR=/app/target \
	-e RUSTC_WRAPPER=sccache -e VERSION=$(VERSION) -e COMMIT_ID=$(COMMIT_ID) \
	-e BUILD_EPOCH=$(BUILD_EPOCH) -e PROJECT_TMP_DIR=$(PROJECT_TMP_DIR) \
	-v "$(PWD)":/app -v $(PROJECT_TMP_DIR):$(PROJECT_TMP_DIR) \
	-v $(CARGO_CACHE)/registry:/usr/local/share/cargo/registry \
	-v $(CARGO_CACHE)/git:/usr/local/share/cargo/git \
	-v $(SCCACHE_CACHE):/root/.cache/sccache -v $(CARGO_TARGET):/app/target \
	-w /app casjaysdev/rust:latest

.DEFAULT_GOAL := help
.PHONY: build release docker test lint format licenses clean help

build:
	@mkdir -p "$(BINDIR)" "$(CARGO_CACHE)/registry" "$(CARGO_CACHE)/git" "$(SCCACHE_CACHE)" "$(CARGO_TARGET)"
	$(CARGO_DOCKER) sh -c '{ [ $$(du -sm target | cut -f1) -lt 40960 ] || find target -mindepth 1 -delete; } && cargo build && cp target/debug/casmux "$(BINDIR)/casmux"'

test:
	@mkdir -p "$(PROJECT_TMP_DIR)/runs" "$(CARGO_CACHE)/registry" "$(CARGO_CACHE)/git" "$(SCCACHE_CACHE)" "$(CARGO_TARGET)"
	$(CARGO_DOCKER) sh -c '{ [ $$(du -sm target | cut -f1) -lt 40960 ] || find target -mindepth 1 -delete; } && cargo test --workspace --all-features --no-fail-fast'

format:
	@mkdir -p "$(CARGO_CACHE)/registry" "$(CARGO_CACHE)/git" "$(SCCACHE_CACHE)" "$(CARGO_TARGET)"
	$(CARGO_DOCKER) cargo fmt --all

lint:
	@mkdir -p "$(CARGO_CACHE)/registry" "$(CARGO_CACHE)/git" "$(SCCACHE_CACHE)" "$(CARGO_TARGET)"
	$(CARGO_DOCKER) sh -c '{ [ $$(du -sm target | cut -f1) -lt 40960 ] || find target -mindepth 1 -delete; } && cargo fmt --all --check && cargo clippy --workspace --all-targets --all-features -- -D warnings && cargo deny check licenses advisories bans sources && cargo audit'

licenses:
	@mkdir -p "$(PROJECT_TMP_DIR)/runs" "$(CARGO_CACHE)/registry" "$(CARGO_CACHE)/git" "$(SCCACHE_CACHE)" "$(CARGO_TARGET)"
	$(CARGO_DOCKER) sh -c 'sh scripts/update-license.sh'

release:
	@mkdir -p "$(RELDIR)" "$(CARGO_CACHE)/registry" "$(CARGO_CACHE)/git" "$(SCCACHE_CACHE)" "$(CARGO_TARGET)"
	$(CARGO_DOCKER) sh -c 'cargo --config .cargo/release-paths.toml build --release --target $(TARGET) && cp target/$(TARGET)/release/casmux "$(RELDIR)/casmux-$(RELEASE_PLATFORM)-$(RELEASE_ARCH)$(RELEASE_EXT)"'

docker:
	docker buildx build --load --annotation "manifest:org.opencontainers.image.title=$(PROJECT_NAME)" --annotation "manifest:org.opencontainers.image.source=https://github.com/$(PROJECT_ORG)/$(PROJECT_NAME)" --build-arg VERSION=$(VERSION) --build-arg COMMIT_ID=$(COMMIT_ID) --build-arg BUILD_EPOCH=$(BUILD_EPOCH) --build-arg BUILD_DATE=$$(date -u -d @$(BUILD_EPOCH) +%Y-%m-%dT%H:%M:%SZ) --build-arg PROJECT_ORG=$(PROJECT_ORG) --build-arg PROJECT_NAME=$(PROJECT_NAME) -f docker/Dockerfile -t ghcr.io/$(PROJECT_ORG)/$(INTERNAL_NAME):latest .

clean:
	@if [ -d "$(BINDIR)" ]; then rm -r -- "$(BINDIR)"; fi
	@if [ -d "$(RELDIR)" ]; then rm -r -- "$(RELDIR)"; fi

help:
	@printf '%s\n' 'build    Build the debug binary in Docker' 'test     Run Rust tests in Docker' 'format   Format Rust code in Docker' 'lint     Run format, Clippy, dependency policy, and audit checks in Docker' 'licenses Regenerate dependency attributions in Docker' 'release  Build a static release binary in Docker' 'docker   Build the runtime image' 'clean    Remove local binary outputs' 'help     Show this message'
