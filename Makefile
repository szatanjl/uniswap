FORGE = forge
FORGE_BUILD_FLAGS =
FORGE_TEST_FLAGS = -vvv
FORGE_LINT_FLAGS = --force -D notes
ANVIL = anvil
CHAIN = localhost

CARGO = cargo
CARGO_BUILD_FLAGS = -r
CARGO_TEST_FLAGS =
CARGO_LINT_FLAGS = -- -D warnings
CARGO_RUN_FLAGS = -r

NPM = npm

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
SLITHER_EXCLUDE_SRC = assembly,divide-before-multiply,incorrect-exp,naming-convention,solc-version,too-many-digits,unused-return
SLITHER_EXCLUDE_SCRIPTS = $(SLITHER_EXCLUDE_SRC),calls-loop,dead-code
SLITHER_EXCLUDE_TESTS = $(SLITHER_EXCLUDE_SRC),calls-loop,cyclomatic-complexity,function-init-state,reentrancy-benign,reentrancy-no-eth


all:

-include config.mk

.PHONY: all contracts bin deps check test lint clean distclean
.PHONY: serve state state-all logs dry-run run
.PHONY: docker docker-run docker-install

all: contracts bin docker

contracts:
	$(FORGE) build $(FORGE_BUILD_FLAGS)

bin:
	$(CARGO) build $(CARGO_BUILD_FLAGS)

deps: node_modules/.deps

check: lint test

test:
	$(FORGE) test $(FORGE_TEST_FLAGS)
	$(CARGO) test $(CARGO_TEST_FLAGS)

lint:
	$(FORGE) build $(FORGE_BUILD_FLAGS) --sizes \
		./contracts/src/LiquidityProvider3.sol ./contracts/src/Swap3.sol
	$(FORGE) lint $(FORGE_LINT_FLAGS)
	$(CARGO) clippy --all-targets $(CARGO_LINT_FLAGS)
	$(SHELLCHECK) $(SHELLCHECK_FLAGS) ./docker/bin/* ./docker/ssh/* \
		./scripts/utils/*.sh
	$(SLITHER) --exclude $(SLITHER_EXCLUDE_SRC) $(SLITHER_FLAGS) ./contracts/src
	$(SLITHER) --exclude $(SLITHER_EXCLUDE_SCRIPTS) $(SLITHER_FLAGS) ./scripts
	$(SLITHER) --exclude $(SLITHER_EXCLUDE_TESTS) $(SLITHER_FLAGS) ./contracts/tests

clean:
	rm -Rf node_modules package-lock.json yarn.lock pnpm-lock.yaml \
		target Cargo.lock foundry.lock

distclean: clean
	rm -f config.mk

serve:
	$(ANVIL) -f $(CHAIN) --host 0.0.0.0 & \
	sleep 5; \
	$(FORGE) script -r localhost --broadcast ./scripts/serve.script.sol; \
	wait

state:
	@echo 'STATE FOR $(CHAIN)'
	$(FORGE) script -r $(CHAIN) ./scripts/state.script.sol

state-all:
	$(FORGE) script -s runAll ./scripts/state.script.sol

logs:
	$(CARGO) run $(CARGO_RUN_FLAGS) -- download

dry-run: node_modules/.deps
	@echo 'DRY-RUN ON $(CHAIN)'
	$(FORGE) script -r $(CHAIN) --ffi ./scripts/run.script.sol

run: node_modules/.deps
	@echo 'RUNNING ON $(CHAIN)'
	$(FORGE) script -r $(CHAIN) --ffi --broadcast ./scripts/run.script.sol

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


node_modules/.deps:
	$(NPM) install
	touch $@
