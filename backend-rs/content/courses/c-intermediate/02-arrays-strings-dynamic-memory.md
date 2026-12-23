# Arrays, strings & dynamic memory

An array is a contiguous block; its name decays to a pointer to the first
element.

```c
int nums[3] = {1, 2, 3};
nums[0] = 10;                 // no bounds checking — your job!
```

## Strings are char arrays ending in '\0'

```c
char name[] = "Ada";          // 4 bytes: 'A' 'd' 'a' '\0'
printf("%zu\n", strlen(name)); // 3   (#include <string.h>)
```

The terminating `\0` is how C knows where a string ends — forget it and
functions read past the end.

## Dynamic memory: malloc / free

For memory whose size or lifetime isn't known at compile time, allocate on the
**heap** and free it yourself:

```c
#include <stdlib.h>
int *arr = malloc(n * sizeof(int));   // allocate
if (arr == NULL) { /* out of memory */ }
// ... use arr ...
free(arr);                            // release — or you leak
arr = NULL;                           // avoid a dangling pointer
```

Every `malloc` needs exactly one `free`. Leaks and double-frees are classic C
bugs — tools like Valgrind and AddressSanitizer catch them.

**Next:** structs and the build process.
