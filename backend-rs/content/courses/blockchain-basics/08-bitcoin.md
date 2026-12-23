# Bitcoin

Bitcoin (BTC) is the first cryptocurrency, launched in 2009 by the pseudonymous
**Satoshi Nakamoto** as "a peer-to-peer electronic cash system". It was the
first design to solve double-spending without a trusted middleman, by combining
a distributed ledger with Proof of Work.

| Property | Value |
|----------|-------|
| Created | January 2009 |
| Max supply | 21 million (fixed) |
| Block time | ~10 minutes |
| Consensus | Proof of Work (SHA-256) |
| Smallest unit | 1 satoshi = 0.00000001 BTC |

## Why it matters

- **Trust math, not institutions** — rules are enforced by code, not a bank.
- **Fixed supply** — 21M cap creates digital scarcity (no money printing).
- **Permissionless & borderless** — anyone can transact, 24/7, censorship-resistant.

## The UTXO model

Bitcoin doesn't store account balances. Instead your wallet owns **Unspent
Transaction Outputs (UTXOs)** — like physical coins. To spend, you consume
whole UTXOs as inputs and create new ones as outputs (the leftover is your
change; the gap is the miner's fee):

```mermaid
flowchart LR
  UA[UTXO 0.5 BTC] --> TX[Transaction]
  UB[UTXO 0.3 BTC] --> TX
  TX --> O1[0.6 BTC to Dave]
  TX --> O2[0.199 BTC change to Alice]
  TX --> FEE[0.001 BTC fee to miner]
```

## Halving

Every ~4 years (210,000 blocks) the block reward halves — 50 → 25 → ... →
3.125 BTC (2024). This steadily slows new supply until the last bitcoin is
mined around 2140.

> Bitcoin is intentionally simple and conservative. Programmable money — smart
> contracts, DeFi — is where chains like Ethereum and Solana go next.
