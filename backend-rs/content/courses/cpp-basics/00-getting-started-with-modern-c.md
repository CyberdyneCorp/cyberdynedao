# Getting started with modern C++

C++ is a compiled, statically-typed language for performance-critical software
— games, browsers, trading systems, embedded. "Modern C++" (C++11 and later)
is far friendlier than its reputation.

```cpp
#include <iostream>

int main() {
    std::cout << "Hello, Cyberdyne!\n";
    return 0;
}
```

You compile, then run:

```bash
g++ -std=c++20 hello.cpp -o hello && ./hello
```

- `#include` pulls in a header; `std::` is the standard-library namespace.
- `main` returns an `int` (0 = success).
- `auto` lets the compiler infer a type: `auto x = 42;` is an `int`.

**Next:** variables, types, and the reference vs pointer distinction.
