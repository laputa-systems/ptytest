.PHONY: test lint coverage publish

# Builds use Forge when it is on PATH (the buildlib forge tool installs it),
# and plain cargo otherwise.
CARGO ?= $(if $(shell command -v forge 2>/dev/null),forge,cargo)

test:
	$(CARGO) test --locked

lint:
	CARGO_BUILD_WARNINGS=deny $(CARGO) check --locked --all-targets --all-features

coverage:
	@mkdir -p .work/coverage
	cargo llvm-cov --locked --branch --json --summary-only \
		--ignore-filename-regex '(^|/)tests/' --output-path .work/coverage/summary.json

publish:
	./tools/bump_minor_release.sh

PYTHON ?= python3

.PHONY: mutants-diff
mutants-diff:
	$(PYTHON) -B tools/mutants_gate.py "$(or $(BASE),origin/main)"

.PHONY: clean
clean:
	@if test -L ./target || { test -e ./target && ! test -d ./target; }; then \
	  printf '%s\n' 'make clean: ./target must be a local build directory' >&2; exit 1; \
	fi
	rm -rf -- ./target
