# Control flow & functions

```c
if (score >= 90) grade = 'A';
else if (score >= 80) grade = 'B';
else grade = 'C';

for (int i = 0; i < 5; i++) printf("%d ", i);

while (x < 10) x++;
do { read(); } while (more());     // body runs at least once

switch (grade) {
    case 'A': puts("great"); break;   // break stops fall-through
    default:  puts("ok");
}
```

## Functions

Declare the prototype before use (often in a header), then define it:

```c
int add(int a, int b);          // declaration (prototype)

int add(int a, int b) {         // definition
    return a + b;
}
```

C passes arguments **by value** — the function gets a copy, so changes to a
parameter don't affect the caller's variable. (To change the caller's data you
pass a pointer — next course.)

**Next:** test what you've learned.
