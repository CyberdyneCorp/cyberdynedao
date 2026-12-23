# Conditionals for debugging

Debugging is reasoning about cause and effect: *if this, then that*. English
**conditionals** express exactly that, and engineers use them constantly.

The **zero conditional** states a general truth or a rule that is always true.
Form: *if* + present, ... present. Use it for how systems behave:

- [[keep]]"If the input is empty, the function returns null."[[/keep]]
- [[keep]]"If the cache is full, it evicts the oldest entry."[[/keep]]
- [[keep]]"The build fails if a test fails."[[/keep]]

The **first conditional** talks about a real, likely future situation. Form:
*if* + present, ... *will* + verb. Use it for plans and predictions:

- [[keep]]"If we add an index, the query will be faster."[[/keep]]
- [[keep]]"If the server restarts, we will lose the in-memory cache."[[/keep]]
- [[keep]]"If you pass a negative number, it will throw an error."[[/keep]]

The **second conditional** talks about a hypothetical or unlikely situation —
useful for "what if" debugging. Form: *if* + past, ... *would* + verb:

- [[keep]]"If the database were down, we would see connection errors."[[/keep]]
- [[keep]]"If I had more memory, the job wouldn't crash."[[/keep]]
- [[keep]]"What would happen if two requests arrived at the same time?"[[/keep]]

Notice the pattern for reasoning about a bug:

> [[keep]]"If the timeout were too short, we would see these errors. We do see
> them — so the timeout is probably too short."[[/keep]]

Two phrases help you talk through a theory out loud:
[[keep]]"It looks like..."[[/keep]] ([[keep]]"It looks like the cache is
stale."[[/keep]]) and [[keep]]"It might be..."[[/keep]] ([[keep]]"It might be a
race condition."[[/keep]]). Conditionals turn a guess into a clear, testable
statement.
