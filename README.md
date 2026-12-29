# OrderLock | Agent Wallet with Real Limits

A small team delegates paid API purchases to a script. A response times out. Can the script pay twice for order 1? OrderLock accepts one payment per sequential order number, even if a retry changes the amount. The vendor and asset are fixed at deployment. The owner keeps its own key.

## How to run

Bash, Rust 1.92.0 with Cargo and Stellar CLI 30.1.0. Use a fresh CLI profile with test-only keys. No environment variables or API keys required. The three aliases must be distinct. With network access to Friendbot and Stellar RPC, run these setup steps once from this directory.

```bash
rustup target add wasm32v1-none
for key in ol-owner ol-agent ol-vendor; do
  stellar keys generate "$key" --network testnet --fund
done
cargo build --locked --release --target wasm32v1-none
```

Run a new testnet deployment and the full purchase scenario with one command.

```bash
bash demo.sh
```

Each run moves 12 test XLM into a fresh escrow. Expect a PASS line showing a 100,000,000 stroop increase for the vendor and zero left in escrow. The agent spends its own test XLM on transaction fees. If the script stops after funding, use ol-owner to invoke revoke then recover on the printed wallet ID before starting over. To run the local contract test, use `cargo test --locked`. Keep Cargo.lock to reproduce the SDK test dependencies.

## Evidence

[Open the deployed wallet](https://lab.stellar.org/r/testnet/contract/CAVJVWALK55PY5TSQAXJTBRSPENYUHSEOYNTKZJSDQNF6IY777VZPEKM) · [CLI transcript](testnet.log)

Testnet, 29 December 2026. WASM SHA-256 `9fdc8eeb9e2c6425336f6678a3c05447aabc35816d125ddcbe9aac86b48ea3d9`. The review environment forwarded CLI JSON-RPC over HTTPS to soroban-testnet.stellar.org through a local transport adapter. The contract ran on public testnet.

- [Upload WASM](https://stellar.expert/explorer/testnet/tx/d5adaa924228e9f6baded7c723bce77e700de333494671d0a7b48f9b9360c9a7)
- [Deploy wallet](https://stellar.expert/explorer/testnet/tx/ae7e92bb0cd27331c1dcfaf7f4e26b8a15174fe21462d9d58f22f0de4b105d8c)
- [Fund 12 XLM](https://stellar.expert/explorer/testnet/tx/9dbcd5d4d9657642c249b0ef0ee5aca15783b4a2fd63efc710bf981ada633c46)
- [Order 1 pays 6 XLM](https://stellar.expert/explorer/testnet/tx/327ca425752f48fcc44d9585712453297f38bcb4915e941466a26d6415baafca)
- [Order 2 pays 4 XLM](https://stellar.expert/explorer/testnet/tx/88b230f685e5f7d981682d36dd2994f353ae9d62d8cd6e7eb8a4d83489bd0814)
- [Revoke agent](https://stellar.expert/explorer/testnet/tx/d4e16c296345d377bd67f3298e2b28996fea87d433212e92a345ba44151301f2)
- [Recover 2 XLM](https://stellar.expert/explorer/testnet/tx/54a31ed3cda4cdee786c0ea902c0599f730b338bea00b45e2d661ae867ff0c7f)

After the first payment, order 1 for 2 XLM failed with #3 (wrong sequence). Order 2 for 5 XLM failed with #5 (only 4 XLM of budget remained despite 6 XLM in escrow). After revocation, order 3 returned #2. These are **RPC simulations**. The CLI stopped before signing or submitting these attempts. No failed transaction hashes are claimed. The final wallet is revoked. Testnet resets can erase public history.

## Trust boundaries

- One task, one asset, one vendor. Inspect the deployed policy before funding. Only send the configured asset. Other tokens cannot be recovered.
- The agent must sign pay. The owner alone can permanently revoke and then recover. A failed token transfer rolls back the budget and sequence. Additional deposits do not replenish the budget.
- Keep the same sequence on retries. A malicious agent can invent new orders up to the lifetime cap. There is no invoice verification, proof of delivery, or automatic reconciliation.
- The agent is a deterministic Bash script. No AI model, paid API, or network timeout is required. The retry is staged. Local tests use simulated authorization for the successful calls. Unaudited testnet prototype.
