# CSTR design

A **continuous stirred-tank reactor (CSTR)**, also called a mixed-flow
reactor, runs continuously: feed enters and product leaves at steady flow,
and the contents are assumed **perfectly mixed**. The critical consequence:
the composition everywhere in the tank equals the **exit** composition. The
reaction therefore proceeds at the *low* rate corresponding to the outlet
concentration - a fundamental drawback of a single CSTR.

At **steady state**, accumulation is zero, so the mole balance is purely
algebraic (in - out + generation = 0):

```text
F_A0 - F_A + r_A * V = 0
  =>  V = ( F_A0 - F_A ) / ( -r_A )
  =>  V = F_A0 * X / ( -r_A )_exit

  F_A0 : molar feed rate of A
  X    : conversion
  (-r_A)_exit : rate evaluated at OUTLET conditions
```

Because the balance is algebraic, CSTR sizing needs no integration - just
evaluate the rate at the exit state. Define the **space time**
`tau = V / v_0` (reactor volume over volumetric feed rate); it is the mean
residence time and the key sizing number.

Worked example - liquid-phase, first order `-r_A = k C_A`,
`k = 0.30 / min`, target `X = 0.80`:

```python
k = 0.30   # 1/min
X = 0.80
# for first order, constant density: tau = X / (k (1 - X))
tau = X / (k * (1.0 - X))
print(f"space time tau = {tau:.1f} min")   # tau = 13.3 min
V = tau * 100.0   # for v0 = 100 L/min  ->  V in litres
print(f"volume V = {V:.0f} L")             # V = 1333 L
```

CSTRs shine for **liquid-phase** reactions, easy **temperature control**
(the large mixed volume is a heat sink), handling **slurries or
suspended solids**, and steady round-the-clock operation. The price is
that operating at exit concentration makes a single CSTR the **largest**
of the ideal reactors for a given conversion - often solved by putting
several in series.

```mermaid
graph LR
    FEED["Feed F A0 at v0"] --> TANK["Perfectly mixed tank"]
    TANK --> EXIT["Exit at conversion X"]
    TANK --> RATE["Rate evaluated at exit concentration"]
    RATE --> SIZE["V equals F A0 X over minus r A"]
    EXIT --> SIZE
```

Remember: a CSTR is well mixed, so it works at the exit rate and its mole
balance is algebraic. Size it with `V = F_A0 X / (-r_A)_exit`; its weakness
is running everywhere at the lowest reaction rate.
