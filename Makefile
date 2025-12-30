FORGE = forge
FORGE_BUILD_FLAGS =
FORGE_TEST_FLAGS = -vvv
FORGE_LINT_FLAGS = --force -D notes
ANVIL = anvil
CHAIN = localhost

all:

-include config.mk

.PHONY: all contracts check test lint clean distclean
.PHONY: serve state state-all

all: contracts

contracts:
	$(FORGE) build $(FORGE_BUILD_FLAGS)

check: lint test

test:
	$(FORGE) test $(FORGE_TEST_FLAGS)

lint:
	$(FORGE) lint $(FORGE_LINT_FLAGS)

clean:
	rm -Rf cache target

distclean: clean
	rm -f config.mk

serve:
	$(ANVIL) -f $(CHAIN)

state:
	@echo 'STATE FOR $(CHAIN)'
	$(FORGE) script -f $(CHAIN) ./scripts/state.script.sol

state-all:
	$(FORGE) script -s runAll ./scripts/state.script.sol
