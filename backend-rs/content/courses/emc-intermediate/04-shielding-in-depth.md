# Shielding in depth

The Basics course showed an ideal shield reflects and absorbs fields
(SE = R + A). In reality, **a shield is only as good as its worst hole** — and real
enclosures are full of holes. Intermediate shielding is mostly about **apertures and
seams**.

**Why holes matter so much.** A slot in a shield acts like a **slot antenna**. Its
leakage depends on the slot's **longest dimension** relative to wavelength: leakage
becomes severe when the slot length approaches **λ/2**, and a shield is effectively
transparent at frequencies where the largest opening is a half-wavelength. The
counter-intuitive rule:

```
Many SMALL holes leak far LESS than one LARGE hole of the same total area.
```

So a ventilation grille of many little holes shields better than one big slot — and
a **long thin seam** (a poorly-bonded lid) is worse than a round hole, because it's
the **longest dimension** that radiates. This is why a 1 mm gap along a seam can
wreck an otherwise excellent enclosure.

**Practical aperture/seam control:**

- **Keep the maximum slot dimension small** relative to the highest frequency of
  concern (keep it ≪ λ/2; a common target is < λ/20).
- **Bond seams frequently** — many short fasteners/contacts, **EMI gaskets**
  (conductive elastomer/fingerstock), and conductive coatings, so lid-to-box
  current flows without gaps.
- **Treat every penetration**: ventilation → **honeycomb** waveguide vents or many
  small holes; displays → **conductive mesh/coating**; connectors → bonded,
  filtered; shafts/buttons → conductive bushings.

**Cables are the biggest "hole."** An unshielded (or poorly-bonded) cable
penetrating the enclosure carries shield-internal noise straight outside, defeating
the shield entirely. **Shielded cables must be bonded 360° to the chassis at
entry** (a "pigtail" ground wire is a classic mistake — it adds inductance and ruins
high-frequency shielding).

**Material choice** depends on the field: **magnetic (H) fields at low frequency**
are hardest to shield and need **high-permeability** material (mu-metal) for
absorption; **electric (E) fields and plane waves** are easy to reflect with any
**good conductor**.

The discipline: **think of the enclosure as a Faraday cage whose performance is set
by its leaks** — apertures, seams, and cable penetrations — not by the nominal SE of
the metal. A theoretically 100 dB shield with one bad seam might deliver 20 dB.
Shielding is **detailing**, and it works with — never instead of — controlling the
source and the return currents.
