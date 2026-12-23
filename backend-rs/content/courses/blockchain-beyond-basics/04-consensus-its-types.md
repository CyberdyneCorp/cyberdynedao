# Consensus & its types

Consensus is the rule that lets thousands of nodes agree on the next block
without a central authority. Different chains make different trade-offs between
**decentralization, security, speed, and energy**.

```mermaid
mindmap
  root((CONSENSUS))
    Proof of Work
      Mining
      Energy heavy
      Bitcoin
    Proof of Stake
      Validators stake
      Energy light
      Ethereum
    Variants
      DPoS
      PoA
      PoH
      BFT
```

| Mechanism | Who may add a block | Notes |
|-----------|---------------------|-------|
| **PoW** (Proof of Work) | first to solve a hash puzzle | secure, energy-heavy — Bitcoin |
| **PoS** (Proof of Stake) | a validator chosen by stake | energy-light — Ethereum, Cardano |
| **DPoS** (Delegated PoS) | a few delegates token-holders vote in | fast, more centralized — EOS, Tron |
| **PoA** (Proof of Authority) | a known, approved set of validators | private/consortium chains |
| **PoH** (Proof of History) | a verifiable clock ordering events | pairs with PoS — Solana |
| **BFT** (Byzantine Fault Tolerant) | validators vote in rounds | fast **finality** — Tendermint/Cosmos |

## Finality

- **Probabilistic** (PoW): a block gets *exponentially* safer as more blocks
  pile on top — Bitcoin users wait ~6 confirmations.
- **Deterministic** (BFT-style): once validators vote, the block is final and
  can't be reverted.

## Attacking consensus

PoW needs **51% of hash power**; PoS needs **51% of stake**. PoS adds
**slashing** — misbehaving validators lose part of their stake, making attacks
costly without burning energy.

**Next:** holding the keys to your coins safely.
