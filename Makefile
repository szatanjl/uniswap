FORGE = forge
FORGE_BUILD_FLAGS =
FORGE_TEST_FLAGS = -vvv
FORGE_LINT_FLAGS = --force --report-unused-suppressions -D notes

CARGO = cargo
CARGO_CHECK_FLAGS =
CARGO_BUILD_FLAGS =
CARGO_TEST_FLAGS =
CARGO_LINT_FLAGS = -- -D warnings
CARGO_RUN_FLAGS = -r

SHELLCHECK = shellcheck
SHELLCHECK_FLAGS = -o all -s sh

SLITHER = slither
SLITHER_FLAGS = --filter-paths contracts/lib/
SLITHER_EXCLUDE_SRC = divide-before-multiply,naming-convention,reentrancy-benign,reentrancy-events,reentrancy-no-eth,solc-version,timestamp,unindexed-event-address,unused-return
SLITHER_EXCLUDE_SCRIPTS = $(SLITHER_EXCLUDE_SRC),calls-loop,dead-code
SLITHER_EXCLUDE_TESTS = $(SLITHER_EXCLUDE_SCRIPTS),function-init-state,too-many-digits

SHA1SUM = sha1sum
SSH = ssh
SCP = scp
SSH_MACHINE =

CHAIN = localhost
WALLET = --ledger --mnemonic-indexes 0


all:

-include config.mk

.PHONY: all contracts bin bin-uniswap bin-uniswapd
.PHONY: check test lint clean distclean install
.PHONY: logs logs-check state state-all dry-run run

all: contracts bin bin-uniswap bin-uniswapd

contracts:
	$(FORGE) build $(FORGE_BUILD_FLAGS)

bin:
	$(CARGO) check $(CARGO_CHECK_FLAGS)
	$(CARGO) build $(CARGO_BUILD_FLAGS)

bin-uniswap:
	$(CARGO) build -r --bin uniswap

bin-uniswapd:
	$(CARGO) build -r --bin uniswapd --target x86_64-unknown-linux-musl

check: lint test

test:
	$(FORGE) test $(FORGE_TEST_FLAGS)
	$(CARGO) test $(CARGO_TEST_FLAGS)

lint:
	$(FORGE) build $(FORGE_BUILD_FLAGS) --sizes contracts/src/LP3.sol
	$(FORGE) lint $(FORGE_LINT_FLAGS)
	$(CARGO) clippy --all-targets $(CARGO_LINT_FLAGS)
	$(SHELLCHECK) $(SHELLCHECK_FLAGS) scripts/*/*.sh
	$(SLITHER) --exclude $(SLITHER_EXCLUDE_SRC) $(SLITHER_FLAGS) contracts/src
	$(SLITHER) --exclude $(SLITHER_EXCLUDE_SCRIPTS) $(SLITHER_FLAGS) scripts
	$(SLITHER) --exclude $(SLITHER_EXCLUDE_TESTS) $(SLITHER_FLAGS) contracts/tests

clean:
	rm -Rf target Cargo.lock foundry.lock

distclean: clean
	rm -f config.mk

install: foundry.toml scripts/uniswapd/uniswapd.sh bin-uniswapd
	rm -Rf target/install
	mkdir -p target/install
	awk ' \
		/^\[/ { if (section) print ""; section = 0 } \
		/^\[external\./ && !/\[external\.accounts\]$$/ { section = 1; line = 1 } \
		/^privkey/ || /^smtp/ || /^uniswap3\.factory/ { line = 1 } \
		/^lp3/ || /^rpc/ { line = 2 } \
		section && line; \
		line < 2 || /\]$$/ { line = 0 } \
	' foundry.toml > target/install/uniswapd.conf
	cp -f scripts/uniswapd/uniswapd.sh target/install/
	cp -f target/x86_64-unknown-linux-musl/release/uniswapd target/install/
	cd target/install && $(SHA1SUM) uniswapd* > sha1sums
	$(SCP) target/install/* $(SSH_MACHINE):/tmp/
	$(SSH) $(SSH_MACHINE) 'cd /tmp && sha1sum -c sha1sums'
	$(SSH) $(SSH_MACHINE) ' \
		cp -f /tmp/uniswapd.conf /etc/ && \
		cp -f /tmp/uniswapd.sh /etc/init.d/uniswapd && \
		cp -f /tmp/uniswapd /usr/local/sbin/ && \
		chmod +x /etc/init.d/uniswapd /usr/local/sbin/uniswapd \
	'

logs:
	$(CARGO) run $(CARGO_RUN_FLAGS) -- download -f

logs-check:
	$(CARGO) run $(CARGO_RUN_FLAGS) -- -cccc check

state:
	@echo 'STATE FOR $(CHAIN)'
	$(FORGE) script -r $(CHAIN) scripts/state.script.sol

state-all:
	$(FORGE) script -s runAll scripts/state.script.sol

dry-run: bin-uniswap
	@echo 'DRY-RUN ON $(CHAIN)'
	$(FORGE) script -r $(CHAIN) --ffi scripts/run.script.sol

run: bin-uniswap
	@echo 'RUNNING ON $(CHAIN)'
	$(FORGE) script -r $(CHAIN) --ffi --broadcast --start-fresh \
		$(WALLET) scripts/run.script.sol
