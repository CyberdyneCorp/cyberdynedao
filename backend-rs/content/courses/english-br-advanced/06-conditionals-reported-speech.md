# Conditionals & reported speech

Two advanced structures let you reason precisely and relay what others said —
both have Portuguese equivalents that don't line up perfectly.

**Conditionals** — "if this, then that". The level of *reality* changes the
tense:

- **Zero** (always true): [[keep]]if[[/keep]] + present, present →
  [[keep]]"If the input is empty, the function returns null."[[/keep]]
- **First** (real future): [[keep]]if[[/keep]] + present, [[keep]]will[[/keep]] →
  [[keep]]"If we add an index, the query will be faster."[[/keep]]
- **Second** (hypothetical): [[keep]]if[[/keep]] + past, [[keep]]would[[/keep]] →
  [[keep]]"If the DB were down, we would see timeouts."[[/keep]]
- **Third** (past regret): [[keep]]if[[/keep]] + past perfect,
  [[keep]]would have[[/keep]] → [[keep]]"If we had tested it, we wouldn't have
  shipped the bug."[[/keep]]

A frequent Brazilian slip: using [[keep]]will[[/keep]] **inside** the if-clause.
English doesn't — say [[keep]]"If it fails, I will retry."[[/keep]], never
"*If it will fail*…".

**Reported (indirect) speech** — relaying what someone said. The tense usually
shifts **one step back** into the past:

| Direct | Reported |
|---|---|
| [[keep]]"The build is green."[[/keep]] | [[keep]]"He said the build was green."[[/keep]] |
| [[keep]]"I fixed it."[[/keep]] | [[keep]]"She said she had fixed it."[[/keep]] |
| [[keep]]"We will deploy."[[/keep]] | [[keep]]"They said they would deploy."[[/keep]] |

Remember [[keep]]tell[[/keep]] needs a person, [[keep]]say[[/keep]] doesn't (from
the intermediate lesson): [[keep]]"She told me the build was green."[[/keep]]

**Reported questions** drop the question word-order and use no question mark:

- Direct: [[keep]]"Is the server up?"[[/keep]] →
  Reported: [[keep]]"He asked if the server was up."[[/keep]] (not "*asked is the
  server up*")
- Direct: [[keep]]"When did it fail?"[[/keep]] →
  Reported: [[keep]]"She asked when it had failed."[[/keep]]

```mermaid
flowchart LR
    A["Direct speech<br/>'I fixed it.'"] --> B["shift tense back"]
    B --> C["Reported<br/>'She said she had fixed it.'"]
```

These structures appear constantly in stand-ups ("he said the API was down") and
postmortems ("if we had alerted earlier…"). Drill the tense-shift until it's
automatic, and your retellings will sound precise and native.
