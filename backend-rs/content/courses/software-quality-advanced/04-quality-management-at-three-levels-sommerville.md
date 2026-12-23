# Quality management at three levels (Sommerville)

Sommerville frames quality management as operating at three **levels of
concern**. Each level owns a different scope of decision:

- **Organizational level** — defines the company's **quality policies,
  standards, and culture**. This is the broad, cross-project layer.
- **Project level** — defines the **quality plan for a specific project**: its
  goals, the processes and standards used, and how delivery will be assured.
- **Product / process level** — observes whether the **software and the
  development process actually meet the criteria** that were defined.

```mermaid
flowchart TB
  ORG["Organizational level: policies, standards, culture"] --> PRJ["Project level: the project's quality plan, goals, standards"]
  PRJ --> PRD["Product/process level: does the software & process meet the criteria?"]
```

**Exam tips.**

- The **organizational level** is the one that defines company-wide policies,
  standards, and culture — it shows up as a *correct* option for "what is a level
  of quality concern".
- When a question describes a **quality plan for the project**, with **goals,
  processes, and standards** used in delivery, associate it with the **project
  level**.

The hierarchy matters: organisational standards constrain what each project's
quality plan may set, and the project plan in turn defines the criteria the
product/process level is checked against. Quality decisions flow **down** the
levels; evidence and findings flow **back up**.
