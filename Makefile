FORGE = forge
FORGE_BUILD_FLAGS =
FORGE_TEST_FLAGS = -vvv
FORGE_LINT_FLAGS = --force --report-unused-suppressions -D notes
CHAIN = localhost
WALLET = --ledger --mnemonic-indexes 0

CARGO = cargo
CARGO_BUILD_FLAGS = -r
CARGO_TEST_FLAGS =
CARGO_LINT_FLAGS = -- -D warnings
CARGO_RUN_FLAGS = -r

DOCKER = docker
DOCKER_FLAGS =
DOCKER_RUN_FLAGS = -it --rm --init --name $(DOCKERNAME) \
	--add-host host.docker.internal:host-gateway \
	-v ./docker/config.cfg:/mnt/config.cfg:ro
DOCKERNAME = uniswap

SHA1SUM = sha1sum
SSH = ssh
SCP = scp
SSH_MACHINE =

SHELLCHECK = shellcheck
SHELLCHECK_FLAGS = -o all -s sh

SLITHER = slither
SLITHER_FLAGS = --filter-paths lib/
SLITHER_EXCLUDE_SRC = divide-before-multiply,naming-convention,reentrancy-benign,reentrancy-events,reentrancy-no-eth,solc-version,timestamp,unindexed-event-address,unused-return
SLITHER_EXCLUDE_SCRIPTS = $(SLITHER_EXCLUDE_SRC),calls-loop,dead-code
SLITHER_EXCLUDE_TESTS = $(SLITHER_EXCLUDE_SCRIPTS),function-init-state,too-many-digits


all:

-include config.mk

.PHONY: all contracts bin check test lint clean distclean
.PHONY: logs logs-check state state-all dry-run run run-force
.PHONY: docker docker-run docker-install

all: contracts bin docker

contracts:
	$(FORGE) build $(FORGE_BUILD_FLAGS)

bin:
	$(CARGO) build $(CARGO_BUILD_FLAGS)

check: lint test

test:
	$(FORGE) test $(FORGE_TEST_FLAGS)
	$(CARGO) test $(CARGO_TEST_FLAGS)

lint:
	$(FORGE) build $(FORGE_BUILD_FLAGS) --sizes ./contracts/src/LP3.sol
	$(FORGE) lint $(FORGE_LINT_FLAGS)
	$(CARGO) clippy --all-targets $(CARGO_LINT_FLAGS)
	$(SHELLCHECK) $(SHELLCHECK_FLAGS) ./docker/bin/* ./docker/ssh/*
	$(SLITHER) --exclude $(SLITHER_EXCLUDE_SRC) $(SLITHER_FLAGS) ./contracts/src
	$(SLITHER) --exclude $(SLITHER_EXCLUDE_SCRIPTS) $(SLITHER_FLAGS) ./scripts
	$(SLITHER) --exclude $(SLITHER_EXCLUDE_TESTS) $(SLITHER_FLAGS) ./contracts/tests

clean:
	rm -Rf target Cargo.lock foundry.lock

distclean: clean
	rm -f config.mk

logs:
	$(CARGO) run $(CARGO_RUN_FLAGS) -- download -f

logs-check:
	$(CARGO) run $(CARGO_RUN_FLAGS) -- -cccc check

state:
	@echo 'STATE FOR $(CHAIN)'
	$(FORGE) script -r $(CHAIN) ./scripts/state.script.sol

state-all:
	$(FORGE) script -s runAll ./scripts/state.script.sol

dry-run: target/release/uniswap
	@echo 'DRY-RUN ON $(CHAIN)'
	$(FORGE) script -r $(CHAIN) --ffi ./scripts/run.script.sol

run: target/release/uniswap
	@echo 'RUNNING ON $(CHAIN)'
	$(FORGE) script -r $(CHAIN) --ffi --broadcast \
		$(WALLET) ./scripts/run.script.sol

run-force: target/release/uniswap
	@echo 'RUNNING ON $(CHAIN)'
	$(FORGE) script -r $(CHAIN) --ffi --broadcast --start-fresh \
		$(WALLET) ./scripts/run.script.sol

docker:
	$(DOCKER) build $(DOCKER_FLAGS) -t $(DOCKERNAME) .

docker-run:
	$(DOCKER) run $(DOCKER_RUN_FLAGS) $(DOCKERNAME)

docker-install: docker/ssh docker/config.cfg docker
	$(DOCKER) image save $(DOCKERNAME) > target/docker.tar
	cd target && $(SHA1SUM) docker.tar > docker.tar.sha1sum
	$(SCP) docker/ssh/* $(SSH_MACHINE):/usr/local/bin/
	$(SCP) docker/config.cfg target/docker.tar target/docker.tar.sha1sum $(SSH_MACHINE):/tmp
	$(SSH) $(SSH_MACHINE) update


target/release/uniswap:
	$(CARGO) build -r
