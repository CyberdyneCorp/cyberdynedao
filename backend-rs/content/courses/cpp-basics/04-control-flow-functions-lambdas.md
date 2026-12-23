# Control flow, functions & lambdas

```cpp
if (score >= 90) grade = 'A';
else if (score >= 80) grade = 'B';
else grade = 'C';

for (int i = 0; i < 5; ++i) std::cout << i;

std::vector<int> v{1, 2, 3};
for (int n : v) std::cout << n;   // range-based for
```

## Functions

```cpp
int add(int a, int b) {
    return a + b;
}
```

## Lambdas (anonymous functions)

Lambdas let you pass behaviour around — essential with the STL algorithms:

```cpp
auto square = [](int x) { return x * x; };
square(5);   // 25

int factor = 10;
auto scale = [factor](int x) { return x * factor; };  // captures factor
```

`[]` is the capture list: `[=]` copies, `[&]` captures by reference.

**Next:** test what you've learned.
