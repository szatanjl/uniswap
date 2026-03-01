#!/bin/sh -Ceu

CHUNK_SIZE=1000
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

block=$(tail -n 1 "${last_chunk}" 2>/dev/null | sed 's/^.* # \([0-9]*\).*$/\1/')
if [ -n "${block}" ]; then
	block=$(( block + 1 ))
else
	block=0
fi

while [ "${block}" -le "${last_block}" ]; do
	printf 'Downloading logs: %s %s %s %d...\n' \
		"${TYPE}" "${CHAIN}" "${ADDR}" "${block}" >&2

	fname=$(printf '%s/%040d' "${LOGS}.d" "${block}")
	{
		./scripts/utils/logs.js "${TYPE}" "${CHAIN}" "${ADDR}" \
			"${block}" "$(( block + CHUNK_SIZE - 1 ))"
		printf '~ # %d\n' "$(( block + CHUNK_SIZE - 1 ))"
	} > "${fname}.tmp"
	mv -f "${fname}.tmp" "${fname}"

	block=$(( block + CHUNK_SIZE ))
done

# shellcheck disable=SC2016
cat "${LOGS}" "${LOGS}.d"/* | sed '$q; /^~ # [0-9]*$/d' > "${LOGS}.tmp"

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
