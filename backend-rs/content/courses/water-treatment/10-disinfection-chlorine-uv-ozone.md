# Disinfection - chlorine, UV, ozone

Filtration clears particles, but pathogens can remain. **Disinfection** is
the final barrier that inactivates bacteria, viruses and protozoa. Three
methods dominate: **chlorine**, **ultraviolet (UV)**, and **ozone**.

**Chlorination** is the workhorse. Chlorine gas or hypochlorite is added and
reacts to form **free chlorine** (HOCl and OCl-), a strong oxidant. Its
great advantage is a lasting **residual**: chlorine stays in the water
through the distribution network, guarding against recontamination all the
way to the tap. WHO recommends a residual of roughly **0.2 to 0.5 mg/L** at
the point of use. Its downside is **disinfection by-products (DBPs)** -
trihalomethanes (THMs) and haloacetic acids form when chlorine reacts with
natural organic matter, so THMs are regulated (EPA limit 80 ug/L).

Disinfection dose is quantified by the **CT concept**:

```text
CT = C * t          [mg.min/L]
    C = disinfectant residual concentration [mg/L]
    t = contact time [min]

A required CT (from tables) delivers a target log-inactivation for a
given pathogen, temperature and pH.

Worked example (contact tank):
  Required CT for the target = 15 mg.min/L
  Available residual C = 1.0 mg/L
  Needed contact time t = CT / C = 15 / 1.0 = 15 min
  If flow Q = 748.8 m3/h, contact volume V = Q * t/60
     V = 748.8 * 15/60 = 187 m3
```

**Ultraviolet (UV)** light damages microbial DNA so organisms cannot
reproduce. It is highly effective against chlorine-resistant
*Cryptosporidium* and *Giardia*, adds no chemicals and forms no DBPs - but
it leaves **no residual**, so it is usually paired with a small chlorine
dose for distribution protection. Dose is measured in mJ/cm2.

**Ozone (O3)** is the strongest common oxidant. It inactivates a very broad
range of pathogens fast, and also oxidizes taste, odour and colour
compounds. It is generated on site (it cannot be stored), is energy
intensive, and leaves no lasting residual - and it can form **bromate** if
the water contains bromide, which is itself regulated.

```mermaid
graph TD
    FILT["Filtered water"] --> DIS{"Disinfection method"}
    DIS -->|"chlorine"| CL["Free chlorine lasting residual"]
    DIS -->|"UV"| UV["UV damages DNA no residual"]
    DIS -->|"ozone"| OZ["Ozone strong oxidant no residual"]
    CL --> NET["Protected in distribution"]
    UV --> BOOST["Add chlorine for residual"]
    OZ --> BOOST
    BOOST --> NET
```

Remember: chlorine gives a protective residual but forms DBPs; UV and ozone
are powerful and chemical-light but leave no residual, so they are paired
with chlorine for the network. Size the dose with CT.
