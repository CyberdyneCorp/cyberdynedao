# Cold wallets & self-custody

Your coins live on-chain; what you actually hold is the **private key** that
authorizes spending them. "Not your keys, not your coins."

| | Hot wallet | Cold wallet |
|--|------------|-------------|
| **Connected** | online (app, exchange, browser) | offline hardware device |
| **Convenience** | high | lower |
| **Attack surface** | large (malware, phishing, exchange hacks) | tiny — keys never leave the device |
| **Use for** | small, day-to-day amounts | long-term savings |

## How a hardware wallet works

A device like a Ledger or Trezor stores the private key in a secure chip. When
you send funds, the transaction is sent **to** the device, you confirm on its
screen, and only the **signature** comes back — the key never touches your
(possibly compromised) computer.

```mermaid
flowchart LR
  PC[Laptop builds tx] --> D[Hardware wallet signs offline]
  D --> PC2[Signed tx returns]
  PC2 --> N[Broadcast to network]
```

## The seed phrase (BIP-39)

Your key is backed up as **12 or 24 words**. Anyone with those words controls
the funds, so:

- write them on paper or steel — **never** a photo, cloud note, or password
  manager;
- store copies in separate secure places;
- nobody legitimate will ever ask for them.

> Self-custody means you are the bank: total control, total responsibility.

**Next:** programmable money on Ethereum.
