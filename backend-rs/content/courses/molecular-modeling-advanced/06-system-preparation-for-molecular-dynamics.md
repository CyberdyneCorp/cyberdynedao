
# System preparation for molecular dynamics

A validated static model is not yet ready to **simulate**. **System preparation** is
the meticulous set of steps that turn coordinates into a stable, physically meaningful
molecular dynamics (MD) input — and skipped steps cause crashes or silent artefacts.

A standard workflow: **clean the structure** (fix missing atoms/residues, remove
crystallographic waters or keep key ones, model missing loops); **assign protonation
and add hydrogens** at the target pH; **parameterise any ligands** (e.g. GAFF +
AM1-BCC); **solvate** in a periodic box of explicit water with a buffer to the box
edge; **neutralise and add salt** (e.g. 0.15 M NaCl) to set ionic strength; then
**relax in stages** — energy minimize, heat to target temperature with restraints,
**equilibrate** in NVT then NPT to settle density, and finally release restraints for
**production MD**. Tools include **CHARMM-GUI**, **AmberTools (tleap)**, **GROMACS**
and **OpenMM**.

```mermaid
flowchart LR
  CLEAN["Clean structure"] --> PROT["Protonate + add H"]
  PROT --> LIG["Parameterise ligands"]
  LIG --> SOLV["Solvate (periodic box)"]
  SOLV --> IONS["Neutralise + add salt"]
  IONS --> MIN["Minimize"]
  MIN --> EQ["Heat + NVT/NPT equilibrate"]
  EQ --> PROD["Production MD"]
```

Equilibration shows up as observables settling: the system temperature relaxes
exponentially toward the thermostat target before production begins:

```plot
{"title": "Temperature equilibration", "xLabel": "time (relative)", "yLabel": "approach to target T", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1 - exp(-0.6*x)", "label": "T relaxing to setpoint", "color": "#2563eb"}]}
```

**Next:** using models to design new molecules.
