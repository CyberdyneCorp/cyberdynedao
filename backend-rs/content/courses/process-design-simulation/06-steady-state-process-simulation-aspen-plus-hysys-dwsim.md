# Steady-state process simulation

A **steady-state simulator** solves the flowsheet assuming conditions do
not change with time: every stream's flow, composition, temperature and
pressure is constant. You build the flowsheet from **unit-operation
blocks** (mixers, reactors, heat exchangers, pumps, distillation columns),
connect them with **streams**, choose a **thermodynamic property method**,
and the solver closes all the **mass and energy balances** plus the
**phase equilibrium** at once.

The major tools:

- **Aspen Plus** - the industry workhorse, especially for chemicals; a
  **sequential-modular** solver that computes blocks in flow order and
  iterates recycles to convergence.
- **Aspen HYSYS** - dominant in oil, gas and refining; strong on
  hydrocarbons and pressure-driven networks.
- **DWSIM** - a free, open-source simulator with the same concepts (unit
  ops, streams, property packages), excellent for learning without a
  licence.

A tear-and-iterate view of how a sequential-modular solver handles a
**recycle**: it guesses the torn stream, marches through the blocks, then
updates the guess until the loop converges.

```mermaid
graph LR
    FEED["Fresh feed"] --> MIX["Mixer"]
    MIX --> RX["Reactor"]
    RX --> SEP["Separator"]
    SEP --> PROD["Product"]
    SEP --> REC["Recycle stream"]
    REC --> MIX
    REC -->|"tear and iterate"| MIX
```

A minimal worked balance a simulator does automatically - a reactor with
80 percent conversion of A, feed 100 kmol/h A plus 100 kmol/h B, reaction
A + B to C:

```text
Basis: 100 kmol/h A, 100 kmol/h B in.  Reaction A + B -> C.
Conversion of A = 0.80  ->  A reacted = 80 kmol/h
  A out = 100 - 80 = 20 kmol/h
  B out = 100 - 80 = 20 kmol/h
  C out = 0 + 80   = 80 kmol/h
  Total out = 20 + 20 + 80 = 120 kmol/h  (moles fall: 2 -> 1)
Overall atom balance closes; the solver does this for every block and
iterates any recycle until inputs match outputs.
```

The engineer's job is not the arithmetic - the solver does that - but
**setting it up correctly**: the right blocks, realistic specifications,
and above all the right property method (next lesson). Garbage
thermodynamics in, garbage flowsheet out.

Remember: a steady-state simulator closes mass, energy and phase-equilibrium
balances over a connected set of unit-operation blocks, iterating recycles
to convergence - it is only as good as the specifications and properties
you give it.
