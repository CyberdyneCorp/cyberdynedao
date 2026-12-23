# Word order: adjectives before nouns, and S-V-O

English word order is stricter than Portuguese, and two habits from Portuguese
cause most mistakes.

**1. Adjectives go BEFORE the noun.** In Portuguese we say
[[keep]]"código limpo"[[/keep]] (noun + adjective). In English the order is
reversed — adjective first:

- [[keep]]clean code[[/keep]] (not "*code clean*")
- [[keep]]a fast server[[/keep]] (not "*a server fast*")
- [[keep]]a critical bug[[/keep]], [[keep]]an open source library[[/keep]]

**2. The sentence order is Subject → Verb → Object (S-V-O).** English rarely
drops the subject, while Portuguese often does ([[keep]]"está funcionando"[[/keep]]
has no visible subject). In English you must include it:

- [[keep]]"It is working."[[/keep]] (not "*Is working*")
- [[keep]]"The test passed."[[/keep]] (subject + verb + …)
- [[keep]]"The parser reads the file."[[/keep]] (subject → verb → object)

```mermaid
flowchart LR
    S["Subject<br/>The function"] --> V["Verb<br/>returns"]
    V --> O["Object<br/>a list"]
    O --> R["The function returns a list."]
```

**3. Always keep the subject — even an empty 'it'.** English uses a "dummy"
[[keep]]it[[/keep]] or [[keep]]there[[/keep]] where Portuguese uses nothing:

- [[keep]]"It is raining."[[/keep]] / [[keep]]"It works."[[/keep]]
- [[keep]]"There is a bug in the code."[[/keep]] ([[keep]]há / existe[[/keep]] →
  [[keep]]there is[[/keep]] / [[keep]]there are[[/keep]])
- [[keep]]"There are three tests failing."[[/keep]]

**4. Questions invert or use do/does.** Portuguese asks with intonation only
([[keep]]"O servidor está no ar?"[[/keep]]). English needs a structure:

- [[keep]]"Is the server up?"[[/keep]] (be-verb moves to the front)
- [[keep]]"Does the build pass?"[[/keep]] (add do/does)

Read your sentences and check three things: is there a subject, is the verb
right after it, and are the adjectives in front of their nouns? Those three
checks fix most Brazilian word-order slips.
