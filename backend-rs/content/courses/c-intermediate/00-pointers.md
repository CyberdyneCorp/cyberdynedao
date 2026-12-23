# Pointers

A **pointer** holds the memory address of another variable. They're the
defining feature of C — and the most common source of bugs.

```c
int x = 42;
int *p = &x;     // & = "address of"; p points at x
printf("%d\n", *p);   // * = "dereference" -> 42
*p = 99;               // writes through the pointer; x is now 99
```

## Why pointers matter: pass-by-reference

C copies arguments, so to let a function modify the caller's variable you pass
its address:

```c
void increment(int *n) { (*n)++; }

int count = 5;
increment(&count);     // count is now 6
```

## NULL and dangling pointers

```c
int *p = NULL;         // points at nothing — check before use
if (p != NULL) *p = 1;
```

Dereferencing `NULL`, or a pointer to freed/out-of-scope memory ("dangling"),
is undefined behaviour — typically a crash. Pointer discipline is C discipline.

**Next:** arrays, strings, and dynamic memory.
