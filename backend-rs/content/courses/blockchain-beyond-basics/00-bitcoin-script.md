# Bitcoin Script

Bitcoin doesn't have "balances" — it has coins (UTXOs) locked by a tiny
program. To spend one you must supply inputs that make that program succeed.
That program is written in **Bitcoin Script**: a simple, **stack-based**
language that is deliberately **not Turing-complete** (no loops, no
recursion) — so validation always terminates and can't hang the network.

## Locking and unlocking

Every coin carries a **locking script** (`scriptPubKey`) — the puzzle. To
spend it you provide an **unlocking script** (`scriptSig`) — the solution. A
node concatenates them and runs the stack machine; the spend is valid if the
script finishes with a truthy value on top of the stack.

## P2PKH — "pay to public-key hash"

The classic locking script proves you own the private key behind an address:

```text
scriptPubKey:  OP_DUP OP_HASH160 <pubKeyHash> OP_EQUALVERIFY OP_CHECKSIG
scriptSig:     <signature> <publicKey>
```

```mermaid
flowchart TD
  P[push sig + pubKey] --> D[OP_DUP duplicates pubKey]
  D --> H[OP_HASH160 hashes it]
  H --> E[OP_EQUALVERIFY: hash == pubKeyHash?]
  E --> C[OP_CHECKSIG: signature valid?]
  C --> R{stack top truthy?}
  R -->|yes| OK([spend allowed])
  R -->|no| NO([rejected])
```

Opcodes push data or pop operands and push results. Because the language is
intentionally limited, richer logic lives off-chain or on programmable chains
like Ethereum.

**Next:** run a tiny stack machine yourself.
