# EMC & EMI design

**EMC** (electromagnetic compatibility) means a product neither **emits** too much
interference nor is too easily **disturbed** by it. It is both a physics problem
and a legal one - a product cannot ship without passing **CISPR/FCC** limits.

## Two halves: emissions and immunity

- **Emissions** - how much energy your board radiates (and conducts onto its
  cables). Limited by **CISPR 32 / FCC Part 15**.
- **Immunity (susceptibility)** - how well it survives external fields, ESD
  zaps, and surges (**IEC 61000** family).

## The root cause: loop area and current

A current loop is a little antenna. Radiated emission rises with the **loop
area**, the **current**, and the **square of frequency**:

$$E \propto \frac{A\,I\,f^2}{r}.$$

So the single most powerful EMC fix is to **shrink loop areas** - which is exactly
the return-path discipline from the Intermediate course. Slide frequency and watch
emission climb steeply with loop area:

```plot
{"title": "Relative radiated emission vs loop area (slide frequency)", "xLabel": "loop area (mm^2)", "yLabel": "relative emission", "xRange": [0, 100], "yRange": [0, 100], "grid": true, "controls": [{"name": "f", "range": [50, 300], "value": 100, "label": "frequency (MHz)"}], "functions": [{"expr": "x*(f/100)^2", "label": "emission ~ A f^2"}]}
```

## The toolkit

| Technique | Attacks |
|-----------|---------|
| Solid ground plane, tight return paths | loop area (emissions + immunity) |
| Slow edge rates (series R, ferrite) | high-frequency harmonic content |
| Filtering (decoupling, ferrites, common-mode chokes) | conducted noise on power/cables |
| Shielding (cans, chassis, gaskets) | radiated coupling |
| Guard traces / ground stitching | crosstalk and field leakage |

## Why edges, not clocks, dominate emissions

A signal's harmonic content extends to about $f_{knee} = 0.35/t_{rise}$. A fast
1 ns edge has strong energy past 350 MHz regardless of the clock rate, and those
high harmonics radiate hardest ($f^2$ above). **Slowing the edges** you do not
need to be fast is free EMC margin.

```mermaid
flowchart LR
  SRC["switching current"] --> LOOP["loop area"]
  LOOP --> EMIT["radiated emission"]
  CABLE["attached cable"] --> ANT["acts as antenna"]
  EMIT --> FAIL["CISPR/FCC test"]
  ANT --> FAIL
```

Cables are notorious: a noisy ground turns an attached cable into an efficient
antenna. **Common-mode chokes** and good connector grounding tame it.

```matlab
trise = 1e-9;
fknee = 0.35/trise;                % ~350 MHz significant bandwidth
```

```python
trise = 1e-9
fknee = 0.35/trise                 # ~350 MHz
```

> **Practical insight:** design for EMC from the **first placement**, not after a
> failed test. 90% of fixes are free at layout time (plane integrity, edge rates,
> decoupling) and expensive afterward (shield cans, ferrites, board respins).

**Next:** the eye closes - advanced signal integrity.
