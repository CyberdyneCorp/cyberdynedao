# Crosstalk: near-end & far-end

**Crosstalk** is unwanted coupling of a signal from one trace (the **aggressor**)
onto a neighbour (the **victim**) through the **mutual capacitance** and **mutual
inductance** between them. As traces get closer and edges get faster, crosstalk
grows — it causes noise, false switching, and timing push-out.

Coupling has two parts that combine differently at each end of the victim:

- **Capacitive coupling** injects current proportional to **dV/dt** (the
  aggressor's voltage edge), flowing **both ways** on the victim.
- **Inductive coupling** injects voltage proportional to **dI/dt** (the
  aggressor's current edge), with a **direction**.

Because of how these add, crosstalk appears as two distinct phenomena:

- **NEXT (Near-End Crosstalk)** — noise at the victim end **closest to the
  aggressor's driver**. Capacitive and inductive contributions **add**; NEXT is
  a relatively wide, same-polarity pulse and saturates for long lines. Dominant
  for signals travelling **opposite** directions.
- **FEXT (Far-End Crosstalk)** — noise at the **far** end. The two contributions
  **subtract**, leaving a **narrow spike** whose amplitude **grows with coupled
  length and edge speed**. Often the more damaging for co-propagating high-speed
  signals.

Crosstalk scales with:

```
↑ coupling  with  ↑ edge speed (dV/dt, dI/dt),  ↑ parallel length,  ↓ spacing,
            and  ↑ distance from the reference plane
```

The cures follow directly:

- **Spacing** — the "3W rule": keep trace-to-trace spacing ≥ 3× trace width to cut
  coupling sharply.
- **A close, continuous reference plane** — tight field confinement reduces mutual
  inductance/capacitance (and is the #1 SI rule generally).
- **Guard traces / ground** between sensitive lines (grounded at both ends).
- **Minimise parallel run length**; cross signals at 90° on adjacent layers.
- **Slower edges** where speed isn't needed.

Crosstalk is a **budget**: each aggressor contributes noise to a victim, and many
aggressors (a bus) sum. SI sign-off allocates a portion of the noise margin to
crosstalk and checks the total stays within it — which you'll estimate next.
