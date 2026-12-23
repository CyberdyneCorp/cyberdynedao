
# Systems, surroundings and control volumes

Thermodynamics is the bookkeeping of energy. Before any equation, you must draw a
boundary and decide what is *inside* (the **system**) and what is *outside* (the
**surroundings**). The boundary may be real (a piston wall) or imaginary (a plane
across a pipe).

```mermaid
flowchart LR
  subgraph CV["Control volume"]
    T[Turbine]
  end
  IN[mass in, h1] --> CV
  CV --> OUT[mass out, h2]
  Q[heat Q] --> CV
  CV --> W[shaft work W]
```

Two framings dominate engineering:

- **Closed system (control mass).** No mass crosses the boundary; energy may.
  Example: gas trapped in a sealed cylinder. Bookkeeping is per *unit mass m*.
- **Open system (control volume).** Mass *and* energy cross the boundary. Example:
  a turbine, pump or nozzle with flowing fluid. Bookkeeping uses *mass flow rate*
  $\dot m$.

An **isolated system** exchanges neither mass nor energy. A boundary that blocks
heat is **adiabatic**; one that allows only heat is **diathermal**.

Choosing the boundary well is half the problem: put it where you know the states.
For a steam power plant we analyse each device (boiler, turbine, condenser, pump)
as its own control volume, then chain them.

**Next:** what we are allowed to measure - properties and state.
