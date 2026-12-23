# Welcome to MATLAB

MATLAB (*Matrix Laboratory*) is a numerical computing language built around
one idea: **everything is a matrix**. A single number is just a 1x1 matrix and
a row vector is 1xN, so the same operators work whether you're adding two
numbers or two thousand.

## Where you type things

- **Command Window** — type an expression, press Enter, see the result now.
- **Editor** — write reusable `.m` script files (you'll do this shortly).
- **Workspace** — every variable you create lives here until you `clear` it.

## Your first expressions

```matlab
2 + 2          % 4
x = 5;         % the ; suppresses output — x is stored silently
y = x .^ 2     % 25  (no semicolon, so MATLAB prints it)
```

A `%` starts a comment. A trailing `;` hides the result but still runs the
line — use it to keep the Command Window tidy.

## Getting help

`help sin` prints quick docs for any function; `doc sin` opens the full page.

**Next:** how MATLAB stores data — variables, vectors, and matrices.
