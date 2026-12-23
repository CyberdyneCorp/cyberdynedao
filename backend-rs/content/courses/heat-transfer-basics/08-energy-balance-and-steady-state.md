
# Energy balance and steady-state

Every heat-transfer problem rests on **conservation of energy**. For a control
volume:

$$\dot E_{in} - \dot E_{out} + \dot E_{gen} = \dot E_{st},$$

inflow minus outflow plus internal generation equals the rate of energy storage.
At **steady state** nothing accumulates ($\dot E_{st}=0$), so inflow plus
generation equals outflow.

A **surface energy balance** has no volume and no storage or generation, so it
simply says: heat arriving equals heat leaving. At a wall exposed to a fluid,
conduction *to* the surface equals convection plus radiation *away*:

$$\underbrace{\frac{k}{L}(T_i - T_s)}_{\text{conduction in}} =
\underbrace{h(T_s - T_\infty)}_{\text{convection out}} +
\underbrace{\varepsilon\sigma(T_s^4 - T_{sur}^4)}_{\text{radiation out}}.$$

This single equation lets you solve for an unknown surface temperature.

```mermaid
flowchart LR
  subgraph CV["Control volume"]
    GEN["E_gen (internal heating)"]
  end
  IN["E_in (q in)"] --> CV
  CV --> OUT["E_out (q out)"]
  CV --> ST["E_st (storage; 0 at steady state)"]
```

```plot
{"title": "Approach to steady state: stored energy decays", "xLabel": "time (units of tau)", "yLabel": "T - T_inf (relative)", "xRange": [0, 6], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-x)", "label": "transient decays to steady state", "color": "#2563eb"}]}
```

The energy balance is the bookkeeping that ties conduction, convection and
radiation together — master it and every later problem becomes substitution.

**Next:** combining conduction across layers — the plane composite wall.
