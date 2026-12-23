# Consensus & Proof of Work

Only one block can be added at a time, and thousands of nodes must agree on
which. The rule they follow is the **consensus mechanism**. The original one,
used by Bitcoin, is **Proof of Work (PoW)**.

## The mining puzzle

Miners race to find a **nonce** that makes the block's hash fall below a
target — in practice, "start with N zeros". Hashing is unpredictable, so the
only way to find it is to try nonces one by one:

```mermaid
flowchart TD
  T[Take block data + nonce] --> H[Hash it]
  H --> Q{Hash starts with N zeros?}
  Q -->|no| I[nonce = nonce + 1] --> T
  Q -->|yes| B[Broadcast block, claim reward]
```

Finding the nonce is **hard** (lots of guessing), but checking it is **instant**
(one hash). That asymmetry is what secures the chain.

## Why it's secure: the 51% attack

To rewrite history an attacker must out-mine the rest of the network combined —
controlling **>50% of the hash power**. For Bitcoin that's billions in hardware
and energy. Even then they could only double-spend their own coins or censor
transactions; they **cannot** steal others' coins or mint new ones.

## Proof of Work vs Proof of Stake

| | Proof of Work | Proof of Stake |
|---|---|---|
| **Who writes** | first to solve the hash puzzle | a validator chosen by stake |
| **Cost to attack** | 51% of hash power | 51% of staked tokens |
| **Energy** | very high | low |
| **Examples** | Bitcoin, Litecoin | Ethereum, Cardano |

**Next:** run a tiny miner yourself.
