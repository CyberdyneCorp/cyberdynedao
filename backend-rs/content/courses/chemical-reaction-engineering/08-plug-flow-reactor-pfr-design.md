# Plug-flow reactor (PFR) design

A **plug-flow reactor (PFR)** is an ideal tube: fluid moves through as a
series of thin "plugs" that do not mix with the plugs ahead or behind, but
are perfectly mixed radially. Concentration changes **continuously along
the length** - high at the inlet, low at the outlet. Because most of the
reactor sits at higher concentration than the exit, a PFR runs at a
**higher average rate** than a CSTR for the same conversion.

Apply the mole balance to a differential slice of volume `dV`. At steady
state it gives a differential design equation you integrate along the
reactor:

```text
F_A0 * dX/dV = -r_A
  =>  V = F_A0 * integral_0^X [ dX / (-r_A) ]

first order, constant density  -r_A = k C_A0 (1 - X) :
    V = (v_0 / k) * ln( 1 / (1 - X) )
    equivalently  tau = (1/k) ln(1/(1-X))
```

Notice the PFR result matches the **batch** result with residence time
`tau` playing the role of batch time `t`. A PFR is, in effect, a batch
reactor carried along in the flow - distance replaces time.

Worked example - first order, `k = 0.30 / min`, `X = 0.80` (same numbers
as the CSTR lesson, for comparison):

```python
import numpy as np

k = 0.30   # 1/min
X = 0.80
tau_pfr = (1.0 / k) * np.log(1.0 / (1.0 - X))
print(f"PFR space time = {tau_pfr:.1f} min")   # 5.4 min

tau_cstr = X / (k * (1.0 - X))
print(f"CSTR space time = {tau_cstr:.1f} min") # 13.3 min
# same duty, the PFR is about 2.5x smaller here
```

PFRs (tubular and packed-bed reactors) are the standard for **gas-phase**
reactions, high throughput, and high conversion per pass. The trade-offs:
harder temperature control (hot spots can form) and pressure drop along
the tube, which the Ergun equation captures for packed beds.

```mermaid
graph LR
    IN["Inlet high concentration"] --> SLICE["Differential slice dV"]
    SLICE --> INTEG["Integrate F A0 dX equals minus r A dV"]
    INTEG --> OUT["Outlet low concentration"]
    OUT --> HIGHRATE["High average rate versus CSTR"]
```

Remember: a PFR changes composition along its length, so its design
equation is an integral - identical in form to the batch equation with
residence time replacing time. For a given conversion it is smaller than a
single CSTR.
