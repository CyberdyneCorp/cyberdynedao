# Risk communication and management

Assessment produces numbers; **risk management** decides what to do about
them, and **risk communication** makes both understandable to the people
affected. These are deliberately kept separate from assessment: the
science should describe risk objectively, while management weighs that
science against costs, benefits, feasibility, law and values.

**Risk management** integrates the risk estimate with other factors -
technical feasibility, economics, equity, and statute - to choose an
action: set a cleanup or discharge limit, require treatment, restrict
land use, or accept the risk with monitoring. The classic hierarchy of
controls is to **eliminate**, then **substitute**, then apply
**engineering controls**, then **administrative controls**, and only last
rely on personal protection - reduce the hazard or the exposure at the
most effective point.

**Risk communication** is the two-way exchange of information about risk.
Its guiding ideas (from Sandman and the US EPA):

- **Perceived risk is not just the numbers.** People react to *outrage*
  factors - is the risk voluntary, familiar, controllable, fair, dreaded?
  A small involuntary risk can alarm more than a large voluntary one.
- **Communicate early, honestly and clearly.** Acknowledge uncertainty
  rather than hide it; trust, once lost, is very hard to regain.
- **Listen.** Treat the public as a partner, address their actual
  concerns, and be transparent about who bears the risk and who benefits.

A useful framing is *perceived risk = hazard + outrage*: managing a
controversy often means addressing outrage (fairness, control, dread), not
only the hazard number.

```mermaid
graph LR
    ASSESS["Risk assessment science"] --> MGMT["Risk management"]
    CONTEXT["Cost feasibility law equity"] --> MGMT
    MGMT --> ACTION["Limits controls remediation"]
    MGMT --> COMM["Risk communication"]
    COMM --> PUBLIC["Affected public dialogue"]
    PUBLIC --> MGMT
```

A worked management trade-off - **cost-effectiveness** of a cleanup:

```text
Cost per case avoided = remediation cost / cancer cases avoided

Cases avoided = risk reduction x exposed population
  risk reduction = 1e-4 - 1e-5 = 9e-5
  population     = 50000
  cases avoided  = 9e-5 x 50000 = 4.5 cases

  remediation cost = 9,000,000 (currency units)
  cost per case    = 9,000,000 / 4.5 = 2,000,000 per case avoided

This figure informs - but does not by itself decide - the action;
equity, dread, legal limits and public input all weigh in.
```

Standards frameworks tie it together: **ISO 14001** environmental
management systems and **ISO 31000** risk management give organizations a
repeatable plan-do-check-act cycle for identifying, treating and
communicating environmental risk over time.

Remember: assessment says how big the risk is; management decides what to
do given costs, law and values; communication is an honest two-way
dialogue that respects outrage as well as numbers.
