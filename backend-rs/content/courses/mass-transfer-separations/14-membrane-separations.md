# Membrane separations

A **membrane** is a thin barrier that lets some species through more easily
than others. Instead of adding heat or a solvent, you apply a **driving
force** - usually a pressure difference - and let selectivity do the work.
The feed splits into the **permeate** (what passes) and the **retentate**
(what is held back). Because there is often no phase change, membranes can
be very energy-efficient.

Pressure-driven membranes form a spectrum by pore size and what they
reject:

- **Microfiltration (MF)** - particles, bacteria (~0.1 micron)
- **Ultrafiltration (UF)** - proteins, macromolecules
- **Nanofiltration (NF)** - multivalent ions, small organics
- **Reverse osmosis (RO)** - dissolved salts; the basis of **seawater
  desalination**

For RO, the applied pressure must first overcome the **osmotic pressure**
that pulls water the wrong way, then provide the net driving force:

```text
Osmotic pressure (van 't Hoff, dilute):
  pi = i . C . R . T
    i = number of ions per formula unit (NaCl -> ~2)
    C = molar concentration, R = gas constant, T = temperature

Water flux through an RO membrane:
  J_w = A_w . (dP - d_pi)
    A_w   = membrane water permeance
    dP    = applied pressure difference
    d_pi  = osmotic pressure difference across the membrane
Net driving force is (applied pressure MINUS osmotic pressure).
```

Performance is judged by **flux** (throughput per area) and **rejection**
(selectivity):

```python
# Salt rejection of an RO membrane
Cf = 35000.0         # mg/L feed salinity (~seawater)
Cp = 350.0           # mg/L permeate salinity
rejection = (1 - Cp/Cf) * 100
print(round(rejection, 1))   # 99.0 percent salt rejected
```

The practical enemy is **fouling** - particles, scale, and biofilm building
on the surface and cutting flux - and **concentration polarization**, where
rejected solute piles up at the membrane face and raises the local osmotic
pressure. Pretreatment, crossflow, and cleaning manage them.

```mermaid
graph LR
    FEED["Pressurized feed"] --> MEM["Selective membrane"]
    MEM --> PERM["Permeate passes through"]
    MEM --> RET["Retentate held back"]
    DP["Applied pressure driving force"] --> MEM
    FOUL["Fouling and polarization cut flux"] --> MEM
```

Remember: a membrane separates by selective permeability under a driving
force, splitting feed into permeate and retentate; for RO the net driving
force is applied pressure minus osmotic pressure, and fouling is the
practical limit.
