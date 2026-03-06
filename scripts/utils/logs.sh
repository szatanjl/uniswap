#!/bin/sh -Ceu

CHUNK_SIZE=10000
TYPE=${1}
CHAIN=${2}
ADDR=${3}
LOGS="logs/${TYPE}-${CHAIN}-${ADDR}.logs"

last_block=$(cast block-number -r "${CHAIN}")

mkdir -p "${LOGS}.d"
rm -Rf "${LOGS}.d"/*.tmp "${LOGS}.tmp"

# shellcheck disable=SC2012
last_chunk=$(ls -r "${LOGS}.d" | head -n 1)
if [ -n "${last_chunk}" ]; then
	last_chunk="${LOGS}.d/${last_chunk}"
else
	last_chunk=${LOGS}
fi

begin=$(tail -n 1 "${last_chunk}" 2>/dev/null | sed 's/^.* # \([0-9]*\).*$/\1/')
if [ -n "${begin}" ]; then
	begin=$(( begin + 1 ))
else
	begin=0
fi

while [ "${begin}" -le "${last_block}" ]; do
	printf 'Downloading logs: %s %s %s %d...\n' \
		"${TYPE}" "${CHAIN}" "${ADDR}" "${begin}" >&2

	end=$(( begin + CHUNK_SIZE - 1 ))
	if [ "${end}" -gt "${last_block}" ]; then
		end=${last_block}
	fi

	fname=$(printf '%s/%040d' "${LOGS}.d" "${begin}")
	{
		./scripts/utils/logs.js "${TYPE}" "${CHAIN}" "${ADDR}" "${begin}" "${end}"
		printf '~ # %d\n' "${end}"
	} > "${fname}.tmp"
	mv -f "${fname}.tmp" "${fname}"

	begin=$(( begin + CHUNK_SIZE ))
done

# shellcheck disable=SC2016
{ cat "${LOGS}"; find "${LOGS}.d" -print0 | sort -z | xargs -0 cat; } |
sed '$q; /^~ # [0-9]*$/d' > "${LOGS}.tmp"

sed 's/ .*$//' "${LOGS}.tmp" | LC_ALL=C sort -c
sed 's/^.* # \([0-9]*\).*$/\1/' "${LOGS}.tmp" | sort -cn

if [ "${TYPE}" = tornado ]; then
	i=0
	sed -n 's/^.* Deposit \([0-9]*\) .*$/\1/p' "${LOGS}.tmp" |
	while read -r li; do
		if [ "${li}" -ne "${i}" ]; then
			printf 'Invalid leafIndex %d != %d\n' "${li}" "${i}" >&2
			exit 1
		fi
		i=$(( i + 1 ))
	done
fi

mv -f "${LOGS}.tmp" "${LOGS}"
rm -Rf "${LOGS}.d"
