# Architecture & design-doc discussions

Discussing architecture means talking about the system at a high level: its
parts, how they connect, and why. You need precise nouns and the language of
structure.

Key vocabulary for describing a system:

| English term | What it means |
|---|---|
| [[keep]]a component[[/keep]] | a distinct part of the system |
| [[keep]]a layer[[/keep]] | a horizontal level (e.g. data, logic, UI) |
| [[keep]]a dependency[[/keep]] | something a component relies on |
| [[keep]]coupling[[/keep]] | how tightly two parts depend on each other |
| [[keep]]scalability[[/keep]] | the ability to handle more load |
| [[keep]]a bottleneck[[/keep]] | the slowest part that limits the whole |

To describe how parts **relate**, use these verbs:

- [[keep]]"The gateway routes requests to the right service."[[/keep]]
- [[keep]]"The auth service depends on the user database."[[/keep]]
- [[keep]]"These two components communicate over a message queue."[[/keep]]
- [[keep]]"This layer is decoupled from the database."[[/keep]]

To explain **design decisions**, the language of reasoning matters. State the
decision, then justify it:

- [[keep]]"We chose an event-driven design so that services stay loosely
  coupled."[[/keep]]
- [[keep]]"The reason we split this out is to scale it independently."[[/keep]]
- [[keep]]"We decided against a monolith because deployments would be too
  risky."[[/keep]]

A design doc usually opens with **context and goals**, then **options
considered**, then the **chosen approach** and its **trade-offs**. Useful
section-opener phrases:

- [[keep]]"The goal of this design is to..."[[/keep]]
- [[keep]]"We considered three options..."[[/keep]]
- [[keep]]"The main risk is..."[[/keep]]
- [[keep]]"For these reasons, we propose..."[[/keep]]

Speak about the system in the **present simple** ([[keep]]"the gateway
routes..."[[/keep]]) even when it is not built yet — in design docs this
"timeless present" describes how the system *will work* by describing how it
*works*.
