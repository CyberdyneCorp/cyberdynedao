
# Membranes, osmosis and transport

The cell membrane is a selectively permeable lipid bilayer. Water moves across it
by **osmosis** down its own chemical potential, generating osmotic pressure
$\Pi = i\,c\,R\,T$ (van 't Hoff). A cell in hypotonic medium swells; in hypertonic
medium it shrinks — tonicity is a matter of pressures and balances.

Solutes cross by several routes. **Passive** transport (simple or facilitated
diffusion) runs downhill and saturates when carriers are full, looking just like
enzyme kinetics. **Active** transport runs uphill at the cost of ATP — the
Na$^+$/K$^+$-ATPase pumps 3 Na$^+$ out and 2 K$^+$ in per ATP, building the
gradients that power nerves and secondary transporters.

```mermaid
flowchart LR
  A[Solute outside] --> B{Gradient?}
  B -->|downhill| C[Passive: channels / carriers]
  B -->|uphill| D[Active: ATP-driven pump]
  C --> E[Cytoplasm]
  D --> E
  D --> F[Gradient stored as potential energy]
```

Facilitated transport saturates like a Michaelis-Menten curve — carriers are a
finite, shared resource.

**Next:** the quantitative laws of enzyme kinetics.
