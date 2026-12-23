# PERT/CPM and the critical path

Once activities are sequenced into a **network**, the **Critical Path
Method (CPM)** finds the **longest path** of dependent activities through
it. That length is the shortest possible project duration, and the
activities on it are **critical** - delay any of them and the whole
project slips.

CPM works by two passes over the network:

- **Forward pass** - compute Early Start (ES) and Early Finish
  (EF = ES + duration) from start to end, taking the latest predecessor.
- **Backward pass** - compute Late Finish (LF) and Late Start
  (LS = LF - duration) from end back to start, taking the earliest successor.
- **Total float** = LS - ES (or LF - EF). Activities with **zero float**
  are on the critical path.

Worked example - a small five-activity network (durations in days):

```text
Activity  Dur  Predecessor
A          4   -
B          6   A
C          3   A
D          5   B, C
E          2   D

Paths and lengths:
  A-B-D-E = 4 + 6 + 5 + 2 = 17 days   <- longest = CRITICAL
  A-C-D-E = 4 + 3 + 5 + 2 = 14 days

Float on C = 17 - 14 shared portion:
  C early finish = 7, but D needs its input by day 10
  total float on C = 3 days (it can slip 3 days safely)

Project duration = 17 days. Critical path = A, B, D, E (float = 0).
```

**PERT** (Program Evaluation and Review Technique) adds **uncertainty**:
each duration gets optimistic (o), most likely (m) and pessimistic (p)
estimates, and the expected duration is a weighted mean:

```text
PERT expected duration:   te = (o + 4m + p) / 6

Example (activity B):  o = 4, m = 6, p = 14
  te = (4 + 4*6 + 14) / 6 = (4 + 24 + 14) / 6 = 42 / 6 = 7 days
```

```mermaid
graph LR
    A["A dur 4"] --> B["B dur 6"]
    A --> C["C dur 3"]
    B --> D["D dur 5"]
    C --> D
    D --> E["E dur 2"]
    E --> END["Finish 17 days"]
```

Remember: the critical path is the chain with zero float that sets the
deadline; watch it relentlessly, and use float on non-critical work to
absorb problems. PERT tells you how confident that deadline is.
