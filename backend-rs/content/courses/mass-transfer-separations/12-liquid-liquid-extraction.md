# Liquid-liquid extraction

Some mixtures cannot be distilled cheaply - the components are heat-sensitive,
close-boiling, or form an azeotrope. **Liquid-liquid extraction (LLE)** offers
another route: add a second, **immiscible solvent** that preferentially
dissolves the target solute, let the two liquid phases separate by density,
and draw off the solute-rich solvent (the **extract**), leaving the depleted
feed (the **raffinate**). Penicillin recovery, aromatics from reformate, and
metal recovery all use it.

The key property is the **distribution (partition) coefficient** - how the
solute splits between the two phases at equilibrium:

```text
Distribution coefficient:
  K_D = (concentration of solute in extract) / (concentration in raffinate)
      = y / x   at equilibrium

A large K_D means the solvent grabs the solute strongly - a good, selective
solvent. Selectivity (relative to the carrier) must also be high, or you
extract the wrong thing too.
```

Doing it in **stages** multiplies the effect. A single mixer-settler gives
one equilibrium stage; a countercurrent cascade (or a rotating-disc or
packed extraction column) stacks many, so fresh solvent always meets the
most-depleted feed - the same countercurrent advantage as absorption.

A worked single-stage extraction:

```text
Single equilibrium stage, dilute solute:
  Feed: F = 100 kg/s carrier, solute fraction x_F = 0.10
  Solvent: S = 100 kg/s, solute-free
  Distribution: K_D = y/x = 4.0

  Extraction factor: E = K_D . (S/F) = 4.0 * (100/100) = 4.0
  Fraction remaining in raffinate = 1/(1 + E) = 1/5 = 0.20
  So one stage removes 80 percent of the solute; a countercurrent cascade
  of a few stages drives it far lower.
```

```python
# Countercurrent cascade: fraction of solute left after N ideal stages
E = 4.0              # extraction factor K_D * S/F
N = 3                # ideal stages
# Kremser-type result for a lean, straight-equilibrium system:
frac_left = (E - 1) / (E**(N + 1) - 1)
print(round(frac_left, 4))   # ~0.0118 -> ~99 percent removed in 3 stages
```

```mermaid
graph LR
    FEED["Feed solute in carrier"] --> MIX["Mix with solvent"]
    SOLV["Fresh solvent"] --> MIX
    MIX --> SETTLE["Settle two liquid phases"]
    SETTLE --> EXT["Extract solute rich solvent"]
    SETTLE --> RAF["Raffinate depleted feed"]
```

Remember: extraction uses a second immiscible solvent and the distribution
coefficient K_D to pull a solute out; a countercurrent cascade of stages
turns a modest per-stage split into a near-complete recovery.
