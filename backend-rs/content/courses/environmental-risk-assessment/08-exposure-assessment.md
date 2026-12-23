# Exposure assessment

**Exposure assessment** is the contact half of risk: it estimates the
magnitude, frequency, duration and route by which people (or organisms)
come into contact with a hazard, and converts that into a **dose** you
can compare against a toxicity value.

The key routes are **ingestion** (water, food, soil), **inhalation**
(air, vapor, dust) and **dermal** contact. For each, you build an
**exposure pathway**: a source, a release, an environmental medium, a
point of contact, and an exposed population. If any link is missing, the
pathway is incomplete and contributes no exposure.

The workhorse equation is the **Chronic Daily Intake (CDI)**, in mg per
kg of body weight per day. For drinking-water ingestion:

```text
CDI = (C x IR x EF x ED) / (BW x AT)

C  = contaminant concentration      (mg per L)
IR = intake rate                    (L per day)
EF = exposure frequency             (days per year)
ED = exposure duration              (years)
BW = body weight                    (kg)
AT = averaging time                 (days)

Example (adult, non-carcinogen):
  C  = 0.05 mg per L      IR = 2 L per day
  EF = 350 days per year  ED = 30 years
  BW = 70 kg              AT = 30 x 365 = 10950 days
  CDI = (0.05 x 2 x 350 x 30) / (70 x 10950)
      = 1050 / 766500
      = 0.00137 mg per kg per day
```

Two modeling choices matter. First, **averaging time**: for
non-carcinogens AT equals the exposure duration (effects track the
exposure period); for carcinogens AT equals a full lifetime (about 70
years, or 25550 days), spreading dose over the whole life. Second, the
**exposure scenario**: a central-tendency (average) estimate versus a
**Reasonable Maximum Exposure (RME)** for the more-exposed individual -
regulators typically protect the RME.

```mermaid
graph LR
    SRC["Contaminant source"] --> MEDIA["Environmental medium"]
    MEDIA --> ROUTE["Ingestion inhalation dermal"]
    ROUTE --> PARAM["Intake parameters IR EF ED BW"]
    PARAM --> CDI["Chronic daily intake"]
    CDI --> RISK["Feeds risk characterization"]
```

Exposure parameters come from standardized references (the EPA Exposure
Factors Handbook, and national equivalents) so assessments are
comparable. Concentrations may come from monitoring or from fate-and-
transport models (air dispersion, groundwater transport).

Remember: exposure assessment produces the dose (CDI) - concentration
times contact, normalized to body weight and time - which is exactly what
the toxicity value from dose-response is compared against.
