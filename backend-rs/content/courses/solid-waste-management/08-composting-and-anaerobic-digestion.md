# Composting and anaerobic digestion

Since roughly half of Brazilian MSW is **organic**, treating that fraction
biologically is the single biggest lever for diverting waste from landfill.
Two processes do it, distinguished by whether oxygen is present.

**Composting** is **aerobic** (with oxygen): microbes oxidise organic
matter into a stable, humus-like soil amendment, releasing CO2, water and
heat. Good compost depends on four controls:

- **C/N ratio** - carbon to nitrogen, ideally about **25:1 to 30:1**. Too
  much nitrogen (green material) smells of ammonia; too much carbon (brown
  material) composts slowly.
- **Moisture** - about 50 to 60 percent.
- **Oxygen** - turning windrows or forced aeration keeps it aerobic.
- **Temperature** - the thermophilic phase reaches 55 to 65 C, which
  sanitises the material (kills pathogens and weed seeds).

**Anaerobic digestion** is **without oxygen**: microbes break organics down
into **biogas** (about 50 to 65 percent methane) plus a nutrient-rich
**digestate**. It captures energy the compost pile would lose as heat, and
suits wet, high-nitrogen feedstocks (food waste, manure).

Blending feedstocks to hit the target C/N ratio is a classic mass balance:

```text
Blending to a target C/N ratio
  Food waste:   C/N = 15,  60 kg,  N-content basis
  Dry leaves:   C/N = 50,  40 kg

  Weighted C/N of the mix (mass-weighted approximation):
    (15 x 60 + 50 x 40) / (60 + 40)
  = (900 + 2000) / 100
  = 2900 / 100
  = 29  ->  within the ideal 25 to 30 band

Add more leaves to raise C/N, more food waste to lower it.
```

```mermaid
graph TD
    ORG["Organic fraction"] --> ROUTE{"Oxygen present"}
    ROUTE -->|"yes aerobic"| COMPOST["Composting windrow"]
    ROUTE -->|"no anaerobic"| DIGEST["Anaerobic digester"]
    COMPOST --> HUMUS["Stable compost soil amendment"]
    DIGEST --> BIOGAS["Biogas for energy"]
    DIGEST --> DIGESTATE["Nutrient rich digestate"]
```

Remember: **compost with air** to make a soil product; **digest without
air** to also capture energy as biogas. Either way, keeping organics out of
the landfill cuts both volume and the methane a landfill would emit.
