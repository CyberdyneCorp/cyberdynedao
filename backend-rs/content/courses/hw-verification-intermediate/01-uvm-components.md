# UVM components

A UVM testbench is assembled from standard **components**, each with one job. Knowing
the roles — and how transactions flow between them — is the core of reading or
building any UVM environment.

```
┌──────────────────── env ─────────────────────────┐
│   ┌──────────── agent ────────────┐               │
│   │  Sequencer → Driver ─────────────→ DUT pins   │
│   │                  Monitor ←──────────┘          │
│   └───────────────────│──────────┘                │
│                       ▼                            │
│              Scoreboard      Coverage              │
└────────────────────────────────────────────────────┘
   ▲ Sequences run on the sequencer (the stimulus)
```

The roles:

- **Sequence item / transaction** — a high-level, often **randomized** object
  representing one operation (a bus read, a packet). The unit you think in.
- **Sequence** — generates a **stream of transactions** (the *what* — the test
  scenario). Sequences are where stimulus is created and randomized; they're
  **reusable and composable** (sequences can call sub-sequences).
- **Sequencer** — arbitrates and routes transactions from sequences to the driver.
- **Driver** — converts each transaction into **actual pin-level activity** on the
  DUT interface, respecting protocol/timing (the *how*). The sequence/driver split
  means stimulus is independent of the signaling.
- **Monitor** — **passively observes** the DUT pins and reconstructs transactions
  (it drives nothing). Feeds the scoreboard and coverage. (Often DUT input and
  output have monitors.)
- **Agent** — a reusable bundle of **sequencer + driver + monitor** for one
  interface/protocol. Can be **active** (drives) or **passive** (monitors only).
  This is the reuse unit — an "AXI agent," a "UART agent."
- **Scoreboard** — the **checker**: receives observed transactions and compares them
  against the **reference model**'s expected results (the lab builds one).
- **Coverage collector** — samples transactions to measure **functional coverage**.
- **Environment (env)** — the top container holding the agents, scoreboard, and
  coverage; envs nest (block env → subsystem env) for hierarchical reuse.
- **Test** — the top-level object that configures the env and **starts sequences**;
  a regression is a **set of tests** (different sequences/seeds/configs).

**The flow in one sentence:** a **test** starts **sequences** that produce
**transactions**, the **sequencer/driver** apply them to the DUT, the **monitor**
observes results, and the **scoreboard** + **coverage** check correctness and
measure completeness — all inside a reusable **env**.

The genius of this structure is **transaction-level thinking + reuse**: you write
randomized scenarios as sequences (portable), wrap each protocol in an agent
(reused across projects), and keep checking (scoreboard) and measurement (coverage)
separate and reusable. It's the same separation-of-concerns and composition that
good software architecture preaches — applied to proving hardware correct.
