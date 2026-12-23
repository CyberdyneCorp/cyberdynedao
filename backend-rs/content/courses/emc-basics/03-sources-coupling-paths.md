# Sources & coupling paths

Every EMC problem is a chain: **source → coupling path → victim**. Remove or weaken
**any link** and the interference goes away. Diagnosing EMC is largely identifying
which is which.

**Sources** of EMI are anything with **fast-changing voltage or current** (high
**dV/dt** or **dI/dt**):

- **Switching regulators / SMPS** — sharp switching edges, a top offender.
- **Clocks & digital edges** — produce energy at the clock frequency **and its
  harmonics** (a 100 MHz clock radiates at 100, 200, 300 MHz …). Fast edges spread
  energy to high harmonics (the rise-time/bandwidth link from the SI track).
- **Motors, relays, ignition, ESD** — broadband impulsive noise.

**Coupling paths** — how energy gets from source to victim — come in four flavours:

- **Conducted** — noise travels along **wires** (power, signal, ground). Dominant
  below ~30 MHz.
- **Radiated** — energy crosses **space** as electromagnetic fields. Dominant above
  ~30 MHz. (The ~30 MHz crossover is roughly where wavelengths shrink enough that
  structures radiate efficiently.)
- **Capacitive (electric-field) coupling** — through **dV/dt** between conductors
  at different potentials (a high-impedance, voltage-driven mechanism).
- **Inductive (magnetic-field) coupling** — through **dI/dt** between current
  loops (a low-impedance, current-driven mechanism). Same physics as crosstalk.

A distinction that runs through all EMC: **differential mode vs common mode**:

- **Differential-mode** noise flows **out one conductor and back the other**
  (the intended loop). Filtered with series/line elements.
- **Common-mode** noise flows the **same direction on all conductors**, returning
  through ground/earth/parasitics. It's the **main radiated-emissions culprit**
  (especially on cables, which act as antennas) and the hardest to control —
  tackled with **common-mode chokes** and good grounding.

The strategy follows the chain directly:

```
attack the SOURCE:  slow edges, spread spectrum, snubbers
break the PATH:     shield (radiated), filter (conducted), separate, twist/route
harden the VICTIM:  input filtering, immunity design, robust thresholds
```

Knowing **which mechanism** (conducted vs radiated, common vs differential,
electric vs magnetic) is dominant tells you which fix will work — applying a
shield to a conducted problem, or a line filter to a radiated one, wastes effort.
This source-path-victim discipline is the backbone of EMC troubleshooting.
