# Control flow: if, for & while

Real programs make **decisions** and **repeat** work. MATLAB groups every
block with the keyword `end` (indenting is style, not syntax). Conditions use
`==`, `~=` (not equal), `&&` (and), `||` (or).

## if / elseif / else

Branches are tested top to bottom; the first true one runs.

```matlab
score = 82;
if score >= 90
    grade = 'A';
elseif score >= 80
    grade = 'B';
else
    grade = 'C';
end
disp(grade)   % B
```

```mermaid
flowchart TD
  A{score at least 90} -->|yes| B[grade A]
  A -->|no| C{score at least 80}
  C -->|yes| D[grade B]
  C -->|no| E[grade C]
```

## for — repeat a known number of times

A `for` walks the columns of whatever you give it; `1:5` is just a row vector.

```matlab
total = 0;
for k = 1:5
    total = total + k;     % 1+2+3+4+5
end
fprintf('total = %d\n', total)   % 15
```

## while — repeat until the condition is false

```matlab
n = 1;
while n < 100
    n = n * 2;   % 1, 2, 4, ... 128 -> stops
end
```

```mermaid
flowchart TD
  S([start]) --> C{condition true}
  C -->|yes| B[run loop body]
  B --> C
  C -->|no| E([exit loop])
```

## break and continue

Inside any loop:

- **`break`** leaves the loop immediately.
- **`continue`** skips the rest of this pass and jumps to the next one.

```matlab
for n = 1:7
    if n == 5
        break;        % stop entirely at 5
    end
    if mod(n, 2) == 0
        continue;     % skip even numbers
    end
    disp(n)           % prints 1, 3
end
```

```mermaid
flowchart TD
  N[next item] --> Q{break?}
  Q -->|yes| X([leave loop])
  Q -->|no| S{continue?}
  S -->|yes| N
  S -->|no| B[run body]
  B --> N
```

> Every `if` / `for` / `while` must be closed with its own `end`.
