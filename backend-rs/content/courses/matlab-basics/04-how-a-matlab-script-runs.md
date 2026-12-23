# How a MATLAB script runs

A **script** is a `.m` file of statements that execute **top to bottom**,
sharing the same workspace as the Command Window. There's no `main()` — the
first line runs first, and each line updates the workspace as the interpreter
walks the file:

```mermaid
flowchart TD
  A[Read next line] --> B{Statement type?}
  B -->|Assignment| C[Store variable in workspace]
  B -->|Expression| D[Evaluate and display]
  C --> E[More lines?]
  D --> E
  E -->|Yes| A
  E -->|No| F([Done])
```

## Printing results

- `disp(value)` — print one value, no name.
- `fprintf("mean = %.2f\n", mean(y))` — formatted, C-style printing.
- Drop the `;` to let MATLAB echo a value with its variable name.

## A small script

```matlab
total = 0;
for k = 1:5
    total = total + k^2;   % 1 + 4 + 9 + 16 + 25
end
fprintf('sum of squares = %d\n', total)   % 55
```

## Scripts vs. functions

A script shares your workspace; a **function** gets its own and takes inputs:

```matlab
function r = rms(v)
    r = sqrt(mean(v .^ 2));
end
```

> Tip: open the **code** lesson next and run a script yourself.
