
# Structure-activity relationships (SAR)

The central craft of medicinal chemistry is reading the **structure–activity
relationship (SAR)**: how systematic changes to a molecule change its biological
activity. By making analogue series and measuring potency, chemists build a map
of which features the target *requires*, *tolerates*, or *rejects*.

Classic SAR moves:

- **Substituent scanning** — vary a position with groups of differing size,
  electronics and lipophilicity (the Topliss scheme orders these efficiently).
- **Homologation** — lengthen a chain to probe a pocket's depth.
- **Ring variation / scaffold hopping** — swap the core while keeping the
  pharmacophore.
- Identifying the **pharmacophore**: the minimal 3D arrangement of features
  (H-bond donor/acceptor, hydrophobe, charge) needed for activity.

A *cliff* is a small structural change causing a large activity jump — evidence
of a specific interaction. Hansch analysis correlates activity with physical
parameters; potency often tracks lipophilicity parabolically, peaking at an
optimum logP and falling on either side:

```plot
{"title": "Hansch: activity vs lipophilicity (parabolic)", "xLabel": "logP of analogue", "yLabel": "log(1/C) potency", "xRange": [-1, 7], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "exp(-0.25*(x-3)^2)", "label": "activity", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  CORE["Lead scaffold"] --> SUB["Substituent scan"]
  CORE --> HOM["Homologation"]
  CORE --> HOP["Scaffold hop"]
  SUB --> SAR["SAR map -> pharmacophore"]
  HOM --> SAR
  HOP --> SAR
```

**Next:** swapping groups intelligently with bioisosteres.
