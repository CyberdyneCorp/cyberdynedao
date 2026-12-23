# Codes, standards and professional regulation

Engineering is trusted with public safety, so it is **regulated**. Two
layers matter: the **technical** rules a design must obey, and the
**professional** rules about who may sign for it.

**Technical codes and standards** set the minimum requirements a design
must meet. In Brazil these are the **ABNT NBR** standards - for example
NBR 6118 (concrete structures), NBR 6122 (foundations), NBR 8681
(actions and safety of structures). Internationally you will meet the
**Eurocodes**, the American **ACI** and **AISC** codes, and **AASHTO**
for highways and bridges. They encode hard-won experience so every
engineer starts from a safe, agreed baseline instead of reinventing it.

**Professional regulation** governs the person. In Brazil the system is:

- **Confea** - the Federal Council of Engineering and Agronomy, which
  sets national rules for the profession.
- **Crea** - the Regional Council in each state, where an engineer
  **registers** and is licensed to practise.
- **ART (Anotacao de Responsabilidade Tecnica)** - the "Technical
  Responsibility Note". For essentially every technical service, the
  responsible engineer files an ART that legally records **who is
  responsible** for that specific work. It ties a named, licensed person
  to the design or execution and is the backbone of accountability.

So a legal, safe project has two things: it **complies with the codes**,
and a **registered engineer takes formal responsibility** for it via an
ART.

```text
Anatomy of an ART (what it records)
-----------------------------------
- The responsible professional (name and Crea registration)
- The contracting client
- The specific service (e.g. "structural design" or "site management")
- The work location and contract value
- The relevant technical activity codes
=> Legally binds a named, licensed engineer to that work.
-----------------------------------
```

```mermaid
graph TD
    CONFEA["Confea federal council sets rules"] --> CREA["Crea regional council registers"]
    CREA --> ENG["Licensed engineer"]
    ENG --> ART["Files an ART per service"]
    ART --> RESP["Legal technical responsibility recorded"]
    CODES["ABNT NBR and international codes"] --> DESIGN["Compliant design"]
    ENG --> DESIGN
    DESIGN --> RESP
```

Remember: codes make the design safe by rule, and the ART filed through
the Confea/Crea system makes a named engineer answerable for it.
