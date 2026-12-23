# Branch prediction

Roughly **one in five** instructions is a branch. A deep, wide, speculative core
has fetched and partly executed *dozens* of instructions before a branch
resolves -- if it guessed wrong, all that work is thrown away. **Branch
prediction** is what keeps the pipeline fed.

## Static prediction

Fixed rules with no runtime state: "predict backward branches taken" (loops
usually repeat), "forward not taken". Cheap, and surprisingly decent for loops.

## Dynamic prediction

Learn from history at runtime:

- **1-bit predictor** -- remember the last outcome; mispredicts **twice** per loop
  (entry and exit).
- **2-bit saturating counter** -- needs **two** wrong guesses to flip, so a loop
  mispredicts only **once** (on exit). The classic baseline.
- **Correlating / two-level** -- index a table by recent global history, capturing
  patterns like "if branch A was taken, branch B usually is too".
- **Tournament / TAGE** -- combine multiple predictors and pick the best per
  branch; modern predictors exceed **95-99%** accuracy.

```mermaid
stateDiagram-v2
  [*] --> StrongNT
  StrongNT --> WeakNT: taken
  WeakNT --> WeakT: taken
  WeakT --> StrongT: taken
  StrongT --> WeakT: not taken
  WeakT --> WeakNT: not taken
  WeakNT --> StrongNT: not taken
```

## BHT and BTB

- **Branch History Table (BHT/PHT)** -- the array of 2-bit counters indexed by
  branch address: predicts the **direction** (taken/not).
- **Branch Target Buffer (BTB)** -- caches the **target address** so the next
  fetch can start immediately, before decode even knows it was a branch.

## The cost of misprediction

A misprediction flushes the speculative work and refills the pipe -- a penalty of
the pipeline depth (10-20+ cycles). The effective CPI penalty is
$\text{branch freq} \times \text{miss rate} \times \text{penalty}$. Even 5%
mispredicts hurt at deep pipelines -- slide the accuracy:

```plot
{"title": "Branch misprediction CPI penalty (slide pipeline depth)", "xLabel": "predictor accuracy", "yLabel": "added CPI from branches", "xRange": [0.8, 1], "yRange": [0, 1], "grid": true, "controls": [{"name": "depth", "range": [5, 20], "value": 15, "label": "misprediction penalty (cycles)"}], "functions": [{"expr": "0.2*(1-x)*depth", "label": "added CPI (20% branches)"}]}
```

```c
/* Why branchless code can win: replace an unpredictable branch with arithmetic */
int max_branchy(int a, int b) { return (a > b) ? a : b; }   /* may mispredict */
int max_branchless(int a, int b) { return a ^ ((a ^ b) & -(a < b)); }
```

```python
# 2-bit saturating counter on a loop pattern (mostly taken, exits once)
def two_bit(outcomes):
    state, mispred = 3, 0   # 3 = strongly taken
    for taken in outcomes:
        pred = state >= 2
        if pred != taken:
            mispred += 1
        state = min(3, state + 1) if taken else max(0, state - 1)
    return mispred
loop = [1] * 9 + [0]        # 9 iterations then exit
print(two_bit(loop * 5))    # only a few mispredicts across 5 loops
```

That state machine above is one **BHT entry** in RTL: a 2-bit counter that
saturates, predicting taken whenever the high bit is set:

```systemverilog
// One 2-bit saturating-counter predictor entry (a single BHT/PHT slot).
module sat2 (
    input  logic clk, rst_n,
    input  logic update,          // pulse when the branch outcome is known
    input  logic taken,           // the actual outcome, sampled on `update`
    output logic predict_taken    // the prediction used at fetch time
);
  logic [1:0] ctr;
  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n)            ctr <= 2'b01;             // weakly not-taken
    else if (update) begin
      if (taken && ctr != 2'b11)  ctr <= ctr + 2'd1; // toward strongly-taken
      if (!taken && ctr != 2'b00) ctr <= ctr - 2'd1; // toward strongly-NT
    end
  end
  assign predict_taken = ctr[1];   // high bit = taken (states 2 and 3)
endmodule
```

> **Practical insight:** unpredictable data-dependent branches (e.g. sorting
> random data) are a top performance killer. Sorting input first, using branchless
> code, or **`__builtin_expect`/`[[likely]]`** hints can all help.

**Next:** going wide with many cores -- and keeping their caches honest.
