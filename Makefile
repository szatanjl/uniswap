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
WALLET = --trezor --mnemonic-indexes 0 --mnemonic-indexes 1


all:

-include config.mk

.PHONY: all contracts bin bin-cli bin-daemon
.PHONY: check test lint clean distclean install
.PHONY: logs logs-check state state-all dry-run run

all: contracts bin bin-cli bin-daemon target/daemon/daemon.conf

contracts:
	$(FORGE) build $(FORGE_BUILD_FLAGS)

bin: target/daemon/daemon.conf
	$(CARGO) check $(CARGO_CHECK_FLAGS)
	$(CARGO) build $(CARGO_BUILD_FLAGS)

bin-cli:
	$(CARGO) build -r --bin cli

bin-daemon: target/daemon/daemon.conf
	$(CARGO) build -r --bin daemon --target x86_64-unknown-linux-musl

check: lint test

test: target/daemon/daemon.conf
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

install: scripts/daemon/openrc.sh bin-daemon target/daemon/daemon.conf
	cp -f scripts/daemon/openrc.sh target/daemon/daemon.sh
	cp -f target/x86_64-unknown-linux-musl/release/daemon target/daemon/daemon.bin
	cd target/daemon && $(SHA1SUM) daemon.* > sha1sums
	$(SCP) target/daemon/daemon.* target/daemon/sha1sums $(SSH_MACHINE):/tmp/
	$(SSH) $(SSH_MACHINE) 'cd /tmp && sha1sum -c sha1sums'
	$(SSH) $(SSH_MACHINE) ' \
		cp -f /tmp/daemon.conf /etc/uniswapd.conf && \
		cp -f /tmp/daemon.sh /etc/init.d/uniswapd && \
		cp -f /tmp/daemon.bin /usr/local/sbin//uniswapd && \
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

dry-run: bin-cli
	@echo 'DRY-RUN ON $(CHAIN)'
	$(FORGE) script -r $(CHAIN) --ffi scripts/run.script.sol

run: bin-cli
	@echo 'RUNNING ON $(CHAIN)'
	$(FORGE) script -r $(CHAIN) --ffi --broadcast --start-fresh \
		$(WALLET) scripts/run.script.sol

target/daemon/daemon.conf: foundry.toml scripts/daemon/generate-config.sol
	mkdir -p target/daemon
	$(FORGE) script scripts/daemon/generate-config.sol
