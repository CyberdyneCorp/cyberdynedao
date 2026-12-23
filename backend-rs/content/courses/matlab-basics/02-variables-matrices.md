# Variables & Matrices

You never declare a type in MATLAB — assign a value and the variable exists.

```matlab
name = "Ada";      % a string
n    = 42;         % a number
v    = [1 2 3 4];  % a row vector
```

## Building matrices

Spaces (or commas) separate columns; semicolons separate rows:

```matlab
A = [1 2 3;
     4 5 6];       % a 2x3 matrix
size(A)            % [2 3]
```

Handy generators: `zeros(2,3)`, `ones(3)`, `eye(3)` (identity), and the
**colon operator** for ranges:

```matlab
t = 0:0.5:2        % [0 0.5 1 1.5 2]  — start:step:stop
```

## Indexing (1-based!)

MATLAB indices start at **1**, not 0.

```matlab
v(1)        % first element
A(2, 3)     % row 2, column 3  -> 6
A(:, 2)     % every row of column 2  -> [2; 5]
v(end)      % last element
```

## Element-wise vs. matrix math

This trips up everyone: `*` is **matrix** multiplication, `.*` is
**element-wise**. The same goes for `./` and `.^`, and `'` transposes.

```matlab
[1 2 3] .* [4 5 6]   % [4 10 18]  element-wise
[1 2 3] *  [4;5;6]   % 32         row x column (dot product)
```

**Next:** turning these expressions into a script that runs top to bottom.
