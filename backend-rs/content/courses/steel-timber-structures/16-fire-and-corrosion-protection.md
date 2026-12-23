# Fire and corrosion protection

A structure must survive its environment over decades, and the two big
durability threats are **fire** and **corrosion**. Steel and timber
behave oppositely under fire, which is one of the most interesting
contrasts in the two materials.

**Steel in fire** - steel does not burn, but it **loses strength and
stiffness sharply as it heats**: by about 550 C it retains roughly half
its yield strength, and unprotected steel in a fire reaches that in
minutes. Because it is thin and conductive, it heats fast. Protection
buys time (a **fire resistance rating** - R30, R60, R90 - minutes to
failure):

- **Intumescent paint** - swells into an insulating char when heated.
- **Boards / sprayed cementitious coatings** - encase the steel.
- **Concrete encasement** or filling hollow sections.
- Design measure: the **section factor** A/V (heated perimeter over
  volume) - chunkier sections heat slower.

**Timber in fire** - counterintuitively, heavy timber performs **well**.
It burns at a slow, **predictable charring rate** (about **0.65 mm/min**
for softwood glulam). The char layer **insulates** the core, which stays
cool and keeps its strength. So you design by **sacrificial charring**:
add extra thickness that is allowed to char away, and check the residual
cross-section. This is why mass-timber (glulam, CLT) can meet fire
ratings - a big section keeps a strong core.

**Corrosion of steel** - steel rusts when exposed to oxygen and moisture,
losing section. Protection:

- **Galvanizing** - a sacrificial zinc coating (the zinc corrodes first).
- **Paint systems / duplex coatings** for aggressive environments.
- **Weathering steel (Cor-Ten)** - forms a stable protective patina.
- **Corrosivity categories** (ISO 12944, C1 to C5/CX) set the system.

Timber's durability enemies are **decay (rot) and insects**, controlled
by keeping it dry, using naturally durable or **preservative-treated**
timber, and detailing to shed water.

```mermaid
graph TD
    DUR["Durability threats"] --> FIRE["Fire"]
    DUR --> CORR["Corrosion and decay"]
    FIRE --> STEELF["Steel loses strength when hot"]
    FIRE --> TIMBERF["Timber chars slowly and insulates"]
    STEELF --> PROT["Intumescent boards encasement"]
    TIMBERF --> SACR["Sacrificial charring residual section"]
    CORR --> GALV["Steel galvanize or coat"]
    CORR --> DECAY["Timber keep dry preservative treatment"]
```

Worked example - residual section of a timber column after 30 min fire:

```text
Glulam column 200 x 200 mm, softwood, fire exposed on all 4 sides.
Design charring rate (notional): beta_n = 0.70 mm/min.
Required fire resistance: R30 (30 minutes).

Char depth on each exposed face:
    d_char = beta_n * t = 0.70 * 30 = 21 mm

Residual ("still-strong") cross-section (both sides of each dimension):
    b_res = 200 - 2 * 21 = 158 mm
    h_res = 200 - 2 * 21 = 158 mm
    A_res = 158 * 158 = 24 964 mm^2  (vs 40 000 mm^2 original)

The inner 158 x 158 mm core is essentially unheated and keeps its full
strength - you check the column on this residual section for the fire
load case. A steel column of similar capacity would need applied fire
protection to survive the same 30 minutes.
```

Remember: heat weakens steel fast (protect it to buy R-minutes) but only
slowly chars timber (design the sacrifice and check the residual core);
against corrosion, galvanize or coat steel and keep timber dry and
treated.
