# 04 - Makefile — VM-ENGINE v0
# Deterministic, offline-by-default build/test/package pipeline.
# Use with a POSIX shell (Git Bash on Windows).

# -------- Settings (override via: make <tgt> MK.PROFILE=release MK.OFFLINE=1 MK.SEED=42) ----------
MK.PROFILE ?= release
MK.OFFLINE ?= 1
MK.SEED    ?= 42

BIN_NAME   ?= vm
FIXDIR     ?= fixtures/annex_b
ARTIFACTS  ?= artifacts
DISTDIR    ?= dist
STAGE      ?= .stage
SOURCE_DATE_EPOCH ?= 0    # seconds since epoch; 0 = 1970-01-01 (reproducible mtimes)

# Cargo runs offline unless explicitly overridden.
CARGO = env CARGO_NET_OFFLINE=$(MK.OFFLINE) cargo

# OS/ARCH detection for bundle names
UNAME_S := $(shell uname -s 2>/dev/null || echo Windows)
ifeq ($(findstring MINGW,$(UNAME_S)),MINGW)
  OS := windows
  EXE := .exe
else ifeq ($(UNAME_S),Windows)
  OS := windows
  EXE := .exe
else ifeq ($(UNAME_S),Darwin)
  OS := macos
  EXE :=
else
  OS := linux
  EXE :=
endif

ARCH_RAW := $(shell uname -m 2>/dev/null || echo amd64)
ifeq ($(ARCH_RAW),x86_64)
  ARCH := x86_64
else ifeq ($(ARCH_RAW),aarch64)
  ARCH := aarch64
else
  ARCH := $(ARCH_RAW)
endif

BIN      := target/$(MK.PROFILE)/$(BIN_NAME)$(EXE)
DISTNAME := $(BIN_NAME)-$(OS)-$(ARCH)
DISTSTAGE := $(STAGE)/$(DISTNAME)

.DEFAULT_GOAL := help
SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c

.PHONY: help fmt lint build test fixtures verify hash dist clean ci

# ----------------------------------- Meta -------------------------------------
help:
	@echo "Targets:"
	@echo "  fmt        - cargo fmt (check)"
	@echo "  lint       - cargo clippy (deny warnings)"
	@echo "  build      - cargo build --locked (profile=$(MK.PROFILE), offline=$(MK.OFFLINE))"
	@echo "  test       - cargo test --locked"
	@echo "  fixtures   - requires the unfinished Annex B runner"
	@echo "  verify     - artifact determinism checks"
	@echo "  hash       - SHA-256 for results/dist artifacts"
	@echo "  dist       - reproducible archives (tar.gz, zip)"
	@echo "  ci         - fmt → lint → build → test → verify"
	@echo "  clean      - remove target/, artifacts/, dist/, .stage/"

# --------------------------------- Quality ------------------------------------
fmt:
	$(CARGO) fmt --all -- --check

lint:
	$(CARGO) clippy --locked --workspace --all-targets -- -D warnings

# --------------------------------- Build/Test ---------------------------------
build:
	$(CARGO) build --locked --profile $(MK.PROFILE)

test:
	$(CARGO) test --locked --workspace

# The Annex B candidates require the full tally pipeline.
fixtures:
	@echo "Annex B tabulation is unavailable. Use make verify for artifact checks." >&2
	@exit 1

# Verify the actual artifact builders with fixed inputs.
verify:
	$(CARGO) test --locked --offline -p vm_pipeline --test artifact_determinism

# ---------------------------------- Hashes ------------------------------------
hash:
	@set -e; \
	if [ -d "$(ARTIFACTS)" ]; then \
	  find "$(ARTIFACTS)" -type f \( -name '*.json' -o -name '*.tar.gz' -o -name '*.zip' \) -print0 | \
	  while IFS= read -r -d '' f; do \
	    if command -v sha256sum >/dev/null 2>&1; then \
	      sha256sum "$$f" > "$$f.sha256"; \
	    else \
	      shasum -a 256 "$$f" > "$$f.sha256"; \
	    fi; \
	  done; \
	fi; \
	if [ -d "$(DISTDIR)" ]; then \
	  find "$(DISTDIR)" -maxdepth 1 -type f \( -name '*.tar.gz' -o -name '*.zip' \) -print0 | \
	  while IFS= read -r -d '' f; do \
	    if command -v sha256sum >/dev/null 2>&1; then \
	      sha256sum "$$f" > "$$f.sha256"; \
	    else \
	      shasum -a 256 "$$f" > "$$f.sha256"; \
	    fi; \
	  done; \
	fi

# ---------------------------------- Dist --------------------------------------
# Produce reproducible tar.gz and zip bundles (sorted entries, fixed mtimes/owners).
dist: build
	@set -e; \
	rm -rf "$(DISTSTAGE)"; mkdir -p "$(DISTSTAGE)"; \
	cp -a "$(BIN)" "$(DISTSTAGE)/$(BIN_NAME)$(EXE)"; \
	[ -f LICENSE ]   && cp -a LICENSE   "$(DISTSTAGE)/" || true; \
	[ -f README.md ] && cp -a README.md "$(DISTSTAGE)/" || true; \
	# Normalize mtimes for reproducibility:
	find "$(DISTSTAGE)" -print0 | xargs -0r touch -d "@$(SOURCE_DATE_EPOCH)"; \
	mkdir -p "$(DISTDIR)"; \
	# Prefer GNU tar (gtar) for --sort=name; fall back to system tar if needed.
	if command -v gtar >/dev/null 2>&1; then \
	  gtar --sort=name --owner=0 --group=0 --numeric-owner --mtime=@$(SOURCE_DATE_EPOCH) \
	       -C "$(STAGE)" -czf "$(DISTDIR)/$(DISTNAME).tar.gz" "$(DISTNAME)"; \
	else \
	  tar --owner=0 --group=0 --numeric-owner --mtime=@$(SOURCE_DATE_EPOCH) \
	      -C "$(STAGE)" -czf "$(DISTDIR)/$(DISTNAME).tar.gz" "$(DISTNAME)"; \
	fi; \
	# Zip without extra metadata; file order comes from directory listing (already normalized).
	( cd "$(STAGE)" && zip -X -q -r "../$(DISTDIR)/$(DISTNAME).zip" "$(DISTNAME)" ); \
	echo "Wrote: $(DISTDIR)/$(DISTNAME).tar.gz and .zip"

# ----------------------------------- CI ---------------------------------------
ci: fmt lint build test verify

# ---------------------------------- Clean -------------------------------------
clean:
	@rm -rf target "$(ARTIFACTS)" "$(DISTDIR)" "$(STAGE)"
