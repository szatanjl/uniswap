#!/bin/sh -Ceu

generate()
{
	anvil --disable-code-size-limit --prune-history \
	      --dump-state "uniswap3-${1}.json" >/dev/null 2>&1 &
	pid=$!

	sleep 2
	forge script -r localhost --broadcast scripts/logs/generate-anvil-uniswap3.sol "${2}"
	sleep 2

	kill "${pid}"
	wait
}

generate 001   1
generate 005  10
generate 03   60
generate 1   200
