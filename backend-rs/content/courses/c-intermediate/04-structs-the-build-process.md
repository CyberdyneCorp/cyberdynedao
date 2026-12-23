# Structs & the build process

A **struct** groups related fields into one type:

```c
struct Point { int x; int y; };

struct Point p = {1, 2};
p.x = 10;                      // dot access
struct Point *pp = &p;
pp->y = 20;                    // -> when you have a pointer

typedef struct { int x, y; } Point;   // typedef drops the `struct` keyword
Point q = {3, 4};
```

## The preprocessor

Runs before compilation — textual substitution:

```c
#include <stdio.h>     // paste in a header
#define PI 3.14159     // constant macro
#define SQ(a) ((a)*(a)) // function-like macro (parenthesise args!)
```

## Multi-file builds

Split declarations into a **header** (`.h`) and code into a `.c`:

```c
// mathutil.h
int add(int a, int b);

// mathutil.c
#include "mathutil.h"
int add(int a, int b) { return a + b; }
```

```bash
gcc -c mathutil.c        # compile -> mathutil.o
gcc main.o mathutil.o -o app   # link objects into a binary
```

Compile each `.c` to an object file, then **link** them — this separate
compilation is how large C projects build.

**Next:** test what you've learned.
