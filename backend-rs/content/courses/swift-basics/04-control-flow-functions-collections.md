# Control flow, functions & collections

```swift
if score >= 90 { grade = "A" } else { grade = "B" }

for i in 1...5 { print(i) }      // 1,2,3,4,5 (closed range)

switch grade {
case "A": print("great")
default:  print("ok")
}
```

## Functions and closures

```swift
func add(_ a: Int, _ b: Int) -> Int { a + b }

let square = { (x: Int) -> Int in x * x }   // a closure
square(5)   // 25
```

## Collections

```swift
var nums = [1, 2, 3]                 // Array
nums.append(4)
let user = ["name": "Ada"]           // Dictionary
let doubled = nums.map { $0 * 2 }    // [2,4,6,8]  ($0 = first arg)
```

`map`, `filter`, and `reduce` take closures and are everywhere in Swift.

**Next:** test what you've learned.
