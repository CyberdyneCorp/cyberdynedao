# Types, variables & operators

Every variable has a fixed type and must be declared before use.

```c
int    count = 42;       // whole number
double ratio = 3.14;     // floating point
char   grade = 'A';      // a single character (a small integer)
const int MAX = 100;     // can't be reassigned
```

## printf format specifiers

`printf` needs a specifier per value — mismatches are a classic bug:

```c
printf("%d items, %.2f ratio, grade %c\n", count, ratio, grade);
//      %d int    %f double      %c char     (%s for strings, %p pointer)
```

## Operators

```c
a + b   a - b   a * b   a / b   a % b      // arithmetic (% is remainder)
==  !=  <  >  <=  >=                        // comparison
&&  ||  !                                   // logical
++a   a--                                   // increment / decrement
```

Watch out: integer division truncates — `7 / 2` is `3`, not `3.5`. Use a
`double` to get `3.5`.

**Next:** control flow and functions.
