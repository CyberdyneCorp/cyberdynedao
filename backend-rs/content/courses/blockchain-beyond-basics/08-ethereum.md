# Ethereum

If Bitcoin is digital gold, **Ethereum is a world computer**. Launched in 2015
by Vitalik Buterin, it lets anyone deploy **smart contracts** — programs that
run exactly as written on every node.

| Property | Value |
|----------|-------|
| Created | 2015 |
| Consensus | Proof of Stake (since 2022) |
| Block time | ~12 seconds |
| Languages | Solidity, Vyper |
| Supply | no hard cap (fee-burning can make it deflationary) |

## Accounts, not UTXOs

Bitcoin tracks unspent outputs; Ethereum keeps running **balances** in
accounts — closer to a bank ledger, and simpler for contracts to reason about.

| | Bitcoin | Ethereum |
|--|---------|----------|
| **Model** | UTXO | Account balances |
| **Question** | "What if money couldn't be printed?" | "What if contracts couldn't be broken?" |

Two account kinds: **EOAs** (controlled by a private key — people) and
**contract accounts** (controlled by their code).

## The EVM and gas

The **Ethereum Virtual Machine** runs contract bytecode on every node. Each
operation costs **gas**, paid in ETH — this both compensates validators and
stops infinite loops (run out of gas → the transaction reverts).

## Composability

Contracts can call other contracts, so protocols snap together like
money-legos — the foundation of DeFi, NFTs, and DAOs.

**Next:** write a contract in Solidity.
