# Getting started with C

C is a small, compiled, statically-typed language that maps closely to how the
machine actually works — which is why Unix, Linux, and most language runtimes
are written in it.

```c
#include <stdio.h>

int main(void) {
    printf("Hello, Cyberdyne!\n");
    return 0;   // 0 means success
}
```

Compile, then run:

```bash
gcc -Wall -std=c17 hello.c -o hello && ./hello
```

- `#include <stdio.h>` pulls in declarations for `printf`.
- `main` is the entry point and returns an `int`.
- `\n` is a newline; statements end with `;`.
- `-Wall` turns on warnings — always keep it on.

**Next:** types, variables, and operators.
