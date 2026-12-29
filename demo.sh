#!/usr/bin/env bash
set -euo pipefail
network=${STELLAR_NETWORK:-testnet}
asset=$(stellar contract id asset --asset native --network "$network")
[[ $asset == CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC ]] || exit 1
owner=$(stellar keys address ol-owner)
agent=$(stellar keys address ol-agent)
vendor=$(stellar keys address ol-vendor)
wasm=target/wasm32v1-none/release/agent_wallet.wasm
id=$(stellar contract deploy --network "$network" --source ol-owner --wasm "$wasm" -- \
  --owner "$owner" --agent "$agent" --vendor "$vendor" --asset "$asset" --cap 60000000 --budget 100000000)
echo "Wallet $id | Vendor $vendor"
invoke() {
  local contract=$1 signer=$2
  shift 2
  stellar contract invoke --network "$network" --id "$contract" --source "$signer" -- "$@"
}
pay() {
  invoke "$id" ol-agent pay --order "$1" --amount "$2"
}
deny() {
  local msg
  if msg=$(pay "$1" "$2" 2>&1); then echo "Unexpected acceptance"; exit 1; fi
  echo "$msg"
  grep -Fq "Error(Contract, #$3)" <<<"$msg"
}
balance() {
  invoke "$asset" ol-owner balance --id "$1" | tr -d '"'
}
before=$(balance "$vendor")
invoke "$asset" ol-owner transfer --from "$owner" --to "$id" --amount 120000000
echo 'Order 1 | pay 6 XLM'
pay 1 60000000
echo 'Retry sequence 1 at 2 XLM | expect #3'
deny 1 20000000 3
echo 'Order 2 at 5 XLM | expect #5'
deny 2 50000000 5
invoke "$id" ol-owner policy
[[ $(balance "$id") == 60000000 ]]
echo 'Order 2 | pay 4 XLM'
pay 2 40000000
invoke "$id" ol-owner revoke
deny 3 10000000 2
invoke "$id" ol-owner recover
after=$(balance "$vendor")
[[ $((after-before)) == 100000000 && $(balance "$id") == 0 ]]
echo "PASS | vendor $before -> $after stroops | wallet 0"
