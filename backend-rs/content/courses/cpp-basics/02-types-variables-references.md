# Types, variables & references

C++ is statically typed — every variable has a fixed type, checked at compile
time.

```cpp
int count = 42;
double ratio = 3.14;
bool ready = true;
std::string name = "Ada";   // #include <string>
const int MAX = 100;        // can't change
auto total = count * 2;     // inferred as int
```

## References vs pointers

A **reference** is an alias for an existing variable; a **pointer** holds an
address and can be reseated or null.

```cpp
int x = 10;
int& ref = x;     // ref IS x
ref = 20;         // x is now 20

int* ptr = &x;    // ptr holds x's address
*ptr = 30;        // dereference to change x
```

Prefer references for "must refer to something"; reach for pointers (or, better,
smart pointers — intermediate course) only when you need nullability or
reseating.

**Next:** making decisions and looping.
