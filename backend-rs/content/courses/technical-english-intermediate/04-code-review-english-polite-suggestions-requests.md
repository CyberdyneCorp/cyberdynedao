# Code-review English (polite suggestions & requests)

Code review can feel harsh if the words are too direct. English softens requests
with **modal verbs** and **hedging phrases** so feedback sounds collaborative,
not commanding.

Compare a **direct** order with a **polite** request — both ask for the same
change:

| Too direct (avoid) | Polite (use this) |
|---|---|
| [[keep]]"Rename this variable."[[/keep]] | [[keep]]"Could we rename this variable?"[[/keep]] |
| [[keep]]"This is wrong."[[/keep]] | [[keep]]"I think there might be an issue here."[[/keep]] |
| [[keep]]"Add a test."[[/keep]] | [[keep]]"Would it make sense to add a test here?"[[/keep]] |
| [[keep]]"Don't do it this way."[[/keep]] | [[keep]]"What do you think about doing it this way instead?"[[/keep]] |

The magic words are the **modals** [[keep]]could[[/keep]],
[[keep]]would[[/keep]], and [[keep]]might[[/keep]], plus softeners like
[[keep]]"maybe"[[/keep]], [[keep]]"perhaps"[[/keep]], and
[[keep]]"I think"[[/keep]]. They turn a command into a suggestion.

It also helps to make suggestions **optional** when they are not blocking. Many
teams use prefixes:

- [[keep]]"Nit: missing a space here."[[/keep]] ([[keep]]nit[[/keep]] = a tiny,
  optional point)
- [[keep]]"Suggestion: we could extract this into a helper."[[/keep]]
- [[keep]]"Question: is this case handled anywhere?"[[/keep]]
- [[keep]]"Blocking: this will break in production."[[/keep]] (must be fixed)

Always pair criticism with **something positive** and ask, don't tell:

> [[keep]]"Nice solution overall! One small thing — could we add a check for
> empty input? Otherwise this looks great to me."[[/keep]]

And when you **receive** feedback, respond graciously:
[[keep]]"Good point, I'll fix that."[[/keep]] or
[[keep]]"Thanks for catching that!"[[/keep]] Polite review English keeps the
team friendly and the code improving.
