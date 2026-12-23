# Vector clocks & causality

Lamport clocks have a gap: `A → B` implies `ts(A) < ts(B)`, but the **converse
fails** — a smaller Lamport timestamp does **not** prove happens-before. So with
Lamport clocks alone you **can't tell** whether two events are causally related or
genuinely **concurrent**. Detecting concurrency matters enormously: concurrent
writes are exactly the **conflicts** a replicated system must reconcile.

**Vector clocks** fix this. Instead of one integer, each process keeps a **vector**
of counters — one entry per process — capturing "what I know about everyone's
progress":

1. Each process `i` keeps `V[i]`, initially all zeros.
2. Before an event, process `i` increments **its own** entry: `V[i][i] += 1`.
3. On **send**, attach the whole vector.
4. On **receive**, take the **element-wise max** of local and received vectors,
   then increment your own entry.

Now you can **compare** two vector timestamps `V(A)` and `V(B)` exactly:

- `V(A) ≤ V(B)` element-wise (and not equal) ⟹ **`A → B`** (A happened-before B).
- `V(B) ≤ V(A)` ⟹ **`B → A`**.
- **Neither** ≤ the other ⟹ **`A ‖ B`** — **concurrent** (a real conflict).

That last case is the payoff: vector clocks **detect concurrency**, which Lamport
clocks cannot. This is how Dynamo-style stores (and Git, conceptually) recognise
that two updates happened independently and need merging — surfacing **siblings**
to the application or auto-resolving with a CRDT (Advanced course).

The cost is **size**: a vector grows with the number of participating nodes, so
large or churning clusters use variants (dotted version vectors, bounded vectors).
But the idea is foundational — you'll implement vector clocks and a concurrency
test next.
