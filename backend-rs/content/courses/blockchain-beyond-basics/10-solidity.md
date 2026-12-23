# Solidity

**Solidity** is the statically-typed language for Ethereum smart contracts. A
`contract` is much like a class: it has persistent **state** (stored on-chain,
so writing costs gas) and **functions** that read or change it.

## Core types

| Type | Use |
|------|-----|
| `uint` / `int` | numbers (`uint` = `uint256`) — counters, balances |
| `address` / `address payable` | account addresses; payable can receive ETH |
| `bool`, `string`, `bytes32` | flags, text, fixed hashes |
| `mapping(key => value)` | on-chain hashmap (e.g. balances) |
| `struct`, `enum`, arrays | grouped / custom data |

## A first contract

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.19;

contract SimpleStorage {
    uint storedData;                 // state — lives on-chain

    function set(uint x) public {    // changes state -> costs gas
        storedData = x;
    }

    function get() public view returns (uint) {  // read-only -> free
        return storedData;
    }
}
```

Functions marked `payable` may receive ETH; `view` functions only read and
cost no gas when called externally.

## Security matters most

A deployed contract is public and immutable, and it holds real money — bugs are
exploits. The classic one is **reentrancy**: a contract calls out to another
*before* updating its own state, letting the callee re-enter and drain funds.

> Follow **checks-effects-interactions**: validate inputs, update your state,
> *then* make external calls. Audit before you deploy.

**Next:** check your knowledge.
