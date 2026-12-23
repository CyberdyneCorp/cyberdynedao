# SystemVerilog for verification

**SystemVerilog (SV)** is the dominant language for both designing and verifying
digital hardware. For **design** it's a superset of Verilog (RTL); for
**verification** it adds powerful, software-like features — it's effectively an
object-oriented programming language aimed at building testbenches. (These are
read-only illustrations; the runnable labs use Python to model the same ideas.)

**Verification-oriented features SV adds beyond RTL Verilog:**

- **Rich data types** — `logic` (4-state: 0,1,X,Z), `bit` (2-state), dynamic
  arrays, **queues**, **associative arrays**, `struct`, `enum` — for modeling
  transactions and scoreboards.
- **Classes & OOP** — `class`, inheritance, polymorphism — to build reusable,
  layered testbench components (the basis of UVM).
- **Constrained randomization** — `rand`/`randc` variables with `constraint`
  blocks, solved by the simulator (next lessons) — the core of modern stimulus.
- **Interfaces** — bundle related signals (and their timing/`clocking` blocks) into
  one connectable unit, cleaning up DUT↔testbench wiring.
- **Assertions (SVA)** — declarative temporal properties (advanced course).
- **Functional coverage** — `covergroup`/`coverpoint`/`cross` to measure what you've
  tested.
- **`program` blocks / fork-join** — manage concurrency and the race between
  testbench and DUT.

A flavour of SV verification code (read-only):

```systemverilog
// A transaction class with constrained-random fields
class alu_txn;
  rand bit [3:0] a, b;
  rand enum {ADD, SUB, AND_, OR_} op;
  constraint c_legal { a < b; }      // solver honours this
endclass

// A simple interface bundling the DUT pins
interface alu_if(input bit clk);
  logic [3:0] a, b, result;
  logic [1:0] op;
endinterface
```

**Why a specialised language?** Hardware verification has needs general languages
lack: **4-state logic** (X/Z for unknowns and tri-states), **time and concurrency**
as first-class (everything happens on clock edges, in parallel), **constrained
randomization** built into the language, and **native coverage/assertions**. SV
unifies design and verification in one ecosystem.

**The bridge to other languages:** SV connects to C/C++ models via **DPI** (Direct
Programming Interface) — often the reference model is written in C/C++ and called
from the SV testbench. And UVM (next course) is a **class library** written *in*
SystemVerilog.

You don't need to be an SV expert to grasp this track — the **concepts** (classes
as reusable components, constrained-random, coverage, assertions) are what matter,
and you'll exercise each in Python. But knowing that SV provides **OOP + randomization
+ concurrency + coverage + assertions** explains *why* it (and UVM on top) is the
industry standard for taping out correct chips.
