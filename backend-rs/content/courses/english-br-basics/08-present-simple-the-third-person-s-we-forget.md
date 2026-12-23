# Present simple & the third-person -s we forget

The single most common Brazilian grammar mistake in English is **forgetting the
-s** on the verb with [[keep]]he[[/keep]], [[keep]]she[[/keep]], or
[[keep]]it[[/keep]]. Portuguese conjugates differently, so our ear doesn't miss
it — but English speakers notice immediately.

The **present simple** describes routines and facts. The form is the base verb,
but with [[keep]]he[[/keep]] / [[keep]]she[[/keep]] / [[keep]]it[[/keep]] (and
any single thing like *the server*, *the function*), you add [[keep]]-s[[/keep]]:

| Subject | Verb |
|---|---|
| [[keep]]I / you / we / they[[/keep]] | [[keep]]write, run, deploy[[/keep]] |
| [[keep]]he / she / it[[/keep]] | [[keep]]writes, runs, deploys[[/keep]] |

- [[keep]]"I write tests."[[/keep]] → [[keep]]"She writes tests."[[/keep]]
- [[keep]]"The server stores the data."[[/keep]] (it → store**s**)
- [[keep]]"The function returns a list."[[/keep]] (it → return**s**)

**Negatives and questions use do/does** — and here the [[keep]]-s[[/keep]] jumps
onto [[keep]]does[[/keep]], so the main verb goes back to its base form:

- [[keep]]"The cache does not store passwords."[[/keep]] (not "*does not
  stores*")
- [[keep]]"Does the function handle empty input?"[[/keep]] (not "*Does … handles*")

```mermaid
flowchart TD
    A["Subject?"] --> B{"he / she / it<br/>or one thing?"}
    B -->|"yes"| C["add -s:<br/>the server stores"]
    B -->|"no (I/you/we/they)"| D["base verb:<br/>we store"]
    C --> E{"negative or question?"}
    D --> E
    E -->|"yes"| F["use do/does +<br/>BASE verb:<br/>does it store?"]
    E -->|"no"| G["keep the -s where it is"]
```

There is no future-tense trap here, just one habit to build: every time the
subject is [[keep]]he[[/keep]], [[keep]]she[[/keep]], [[keep]]it[[/keep]], or a
single noun, your verb needs [[keep]]-s[[/keep]] — unless [[keep]]do[[/keep]] or
[[keep]]does[[/keep]] already took it. Say [[keep]]"it works, she runs, the build
passes"[[/keep]] out loud until the [[keep]]-s[[/keep]] feels natural.
