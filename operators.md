# Comprehensive Guide to Operators & Expressions in Rust

> **Language:** English | [Tiếng Việt](./operators.vi.md)

This document summarizes all **operators, arithmetic, comparisons, logic, bitwise operations, and Rust-specific operators**, while directly comparing them against habits from **JavaScript / TypeScript, Java, and C** to help you avoid common compilation errors.

---

## Table of Contents

1. ["Detox" Comparison Table: Operators That DO NOT EXIST in Rust](#1-detox-comparison-table-operators-that-do-not-exist-in-rust)
2. [Arithmetic Operators](#2-arithmetic-operators)
3. [Assignment & Compound Assignment Operators](#3-assignment--compound-assignment-operators)
4. [Comparison Operators](#4-comparison-operators)
5. [Logical & Negation Operators](#5-logical--negation-operators)
6. [Bitwise Operators](#6-bitwise-operators)
7. [Range Operators](#7-range-operators)
8. [Borrow & Dereference Operators](#8-borrow--dereference-operators)
9. [Error Handling, Pattern Matching & Flow Operators](#9-error-handling-pattern-matching--flow-operators)
10. [The `as` Casting Operator](#10-the-as-casting-operator)
11. [Operator Precedence](#11-operator-precedence)
12. [Advanced: Operator Overloading with `std::ops`](#12-advanced-operator-overloading-with-stdops)

---

## 1. "Detox" Comparison Table: Operators That DO NOT EXIST in Rust

When coming from JS/TS, Java, or C to Rust, you will hit compile errors if you type out of old habit. Use this replacement guide:

| Habit from JS / TS / Java / C    | Exists in Rust? | Idiomatic Rust Equivalent            | Why Rust Was Designed This Way                                                                    |
| :------------------------------- | :-------------: | :----------------------------------- | :------------------------------------------------------------------------------------------------ |
| `i++` or `++i`                   |     **No**      | `i += 1;`                            | Avoids hidden side effects inside expressions and evaluation-order ambiguity                      |
| `i--` or `--i`                   |     **No**      | `i -= 1;`                            | Same reason as above                                                                              |
| `a ? b : c` (ternary operator)   |     **No**      | `if a { b } else { c }`              | In Rust, `if/else` itself is already an **expression** that returns a value                       |
| `===` and `!==` (strict equal)   |     **No**      | `==` and `!=`                        | Rust performs static type checking at compile time; differing types **never compile**             |
| `~` (bitwise NOT)                |     **No**      | `!x` (use `!`)                       | Rust reuses `!` for both boolean NOT and bitwise NOT on integers                                  |
| `**` (exponentiation)            |     **No**      | `x.pow(3)` or `f.powi(3)`            | Exponentiation is handled by methods; `^` in Rust is **bitwise XOR**                              |
| `?.` (optional chaining)         |     **No**      | `?` operator, `.and_then()`, `match` | Rust uses explicit `Option<T>`, with no implicit `null` / `undefined` values                      |
| `??` (nullish coalescing)        |     **No**      | `opt.unwrap_or(default)`             | Same as above, handled via methods on `Option<T>`                                                 |
| `a = b = c = 0;` (chained assign)|     **No**      | Separate declarations/assignments    | Assignment `=` in Rust returns `()` (unit type), not the assigned value                           |

---

## 2. Arithmetic Operators

| Operator | Name                | Example                  | Result                      | Important Notes                                                                           |
| :------: | :------------------ | :----------------------- | :-------------------------- | :---------------------------------------------------------------------------------------- |
| **`+`**  | Addition            | `10 + 3`                 | `13`                        | Same numeric type                                                                         |
| **`-`**  | Subtraction / Neg   | `10 - 3`, `-x`           | `7`, `-x`                   | Watch out for underflow when subtracting unsigned types (`u8`, `u32`)                     |
| **`*`**  | Multiplication      | `10 * 3`                 | `30`                        |                                                                                           |
| **`/`**  | Division            | `10 / 3`<br>`10.0 / 3.0` | `3`<br>`3.3333333333333335` | Integer divided by integer **always truncates toward 0** (like C/Java, unlike JS floats)  |
| **`%`**  | Remainder (Modulo)  | `10 % 3`<br>`-10 % 3`    | `1`<br>`-1`                 | Sign of the result **matches the dividend** (the left-hand operand)                       |

### 3 "Survival" Rules for Arithmetic in Rust:

#### Rule 1: ZERO Implicit Type Coercion

In JS you can write `5 + 2.5` and get `7.5`. In C/Java `int` implicitly widens to `double`. However, **Rust strictly requires both operands to have the exact same type**:

```rust
let a: i32 = 10;
let b: f64 = 2.5;

// let c = a + b;           // COMPILE ERROR: cannot add `f64` to `i32`
let c = a as f64 + b;       // Valid: cast a to f64 then add
let d = a + (b as i32);     // Valid: cast b to i32 (drops fractional part) -> 10 + 2 = 12
```

#### Rule 2: Division by Zero

- **Integer division by 0:**
  - If a constant expression (`10 / 0`): the compiler rejects it at compile time (`attempt to divide by zero`).
  - If via a variable at runtime: the program **panics immediately**.
- **Floating-point (`f32`, `f64`) division by 0:** Follows IEEE 754, just like JS/Java:
  ```rust
  let x = 1.0 / 0.0;  // = inf (positive infinity)
  let y = -1.0 / 0.0; // = -inf (negative infinity)
  let z = 0.0 / 0.0;  // = NaN (Not a Number)
  ```

#### Rule 3: Exponentiation Does Not Use `^` or `**`

```rust
// let x = 2 ** 3;          // COMPILE ERROR: Rust has no ** operator
// let x = 2 ^ 3;           // WARNING: This is bitwise XOR (2 ^ 3 = 1), NOT 8!

let x = 2i32.pow(3);        // = 8 (integer raised to unsigned u32 power)
let y = 2.0f64.powi(3);     // = 8.0 (float raised to integer power)
let z = 2.0f64.powf(0.5);    // = 1.4142... (square root, float raised to float power)
```

---

## 3. Assignment & Compound Assignment Operators

| Operator                      | Equivalent          | Requirement                         |
| :---------------------------- | :------------------ | :---------------------------------- |
| `x = y`                       | Assign value        | `x` must be declared with **`let mut`** |
| `x += y`                      | `x = x + y`         | `x` must be `mut` and same type as `y` |
| `x -= y`                      | `x = x - y`         | `x` must be `mut`                   |
| `x *= y`                      | `x = x * y`         | `x` must be `mut`                   |
| `x /= y`                      | `x = x / y`         | `x` must be `mut`                   |
| `x %= y`                      | `x = x % y`         | `x` must be `mut`                   |
| `x &= y`, `x \|= y`, `x ^= y` | Bitwise and assign  | Applies to integers or `bool`       |
| `x <<= y`, `x >>= y`          | Bit shift & assign  | `x` must be `mut`                   |

### Mental Trap from C/Java/JS: Assignment in Rust Returns `()`

In C/JS, you can write:

```javascript
// JS / C:
if ((val = getNext()) !== null) { ... }
a = b = c = 10;
```

In **Rust, assignment evaluates to the unit type `()` (empty)**, so the code above is **illegal**:

```rust
let mut x = 5;
// if (x = 10) { }   // Immediate COMPILE ERROR!
// The return type is () rather than bool.
// This 100% prevents the classic typo of writing `=` instead of `==`!
```

---

## 4. Comparison Operators

All comparison operators return **`bool`** (`true` or `false`).

| Operator | Meaning               | Example                      |                Result                |
| :------: | :-------------------- | :--------------------------- | :----------------------------------: |
| **`==`** | Equal to              | `5 == 5`<br>`"abc" == "abc"` | `true`<br>`true` (compares contents!) |
| **`!=`** | Not equal to          | `5 != 3`                     |                `true`                |
| **`<`**  | Less than             | `3 < 5`                      |                `true`                |
| **`>`**  | Greater than          | `5 > 3`                      |                `true`                |
| **`<=`** | Less than or equal    | `5 <= 5`                     |                `true`                |
| **`>=`** | Greater than or equal | `5 >= 6`                     |               `false`                |

### Special Comparison Notes in Rust:

#### 1. Comparing Strings (`String` and `&str`)

In Java, `s1 == s2` compares object references (requiring `.equals()`). In Rust, `==` **directly compares the UTF-8 contents** of two strings:

```rust
let s1 = String::from("hello");
let s2 = "hello";
println!("{}", s1 == s2); // Prints `true`! Super natural!
```

#### 2. Both Sides Must Have the Same Type

```rust
let a: i32 = 5;
let b: u32 = 5;
// println!("{}", a == b); // COMPILE ERROR: can't compare `i32` with `u32`
println!("{}", a == b as i32); // Valid
```

#### 3. The `NaN` Trap (IEEE 754)

`NaN` (Not a Number) **is not equal to anything, not even itself**:

```rust
let nan = f64::NAN;
println!("{}", nan == nan); // prints `false`!
println!("{}", nan.is_nan()); // Proper way: use `.is_nan()` to check
```

For this reason, in Rust's trait system, floats only implement `PartialEq` and `PartialOrd` — they **do NOT implement `Eq` or `Ord`** (you cannot sort a float array with plain `.sort()`; you must use `.sort_by()`!).

---

## 5. Logical & Negation Operators

Only applicable to **`bool`** (`true` / `false`).

| Operator   | Name        | Behavior                                                              | Example                         |
| :--------: | :---------- | :-------------------------------------------------------------------- | :------------------------------ |
|  **`&&`**  | Logical AND | **Short-circuiting:** if left is `false`, right side **does not run** | `is_admin && has_permission()`  |
| **`\|\|`** | Logical OR  | **Short-circuiting:** if left is `true`, right side **does not run**  | `is_owner \|\| is_super_user()` |
|  **`!`**   | Logical NOT | Inverts the boolean value                                             | `!is_empty`                     |

### Big Difference from JS/TS: No Truthy / Falsy

In JS you can write:

```javascript
// JS: 0, "", null, undefined are all falsy
if (userName) { ... }
if (items.length) { ... }
```

In **Rust, the condition in `if` and `while` MUST be an expression of type `bool`**:

```rust
let count = 0;
// if count { }             // COMPILE ERROR: expected `bool`, found integer
if count > 0 { }            // Valid

let name = String::new();
// if name { }              // COMPILE ERROR: expected `bool`, found `String`
if !name.is_empty() { }     // Valid
```

### Replacing the Ternary Operator `? :`

Because every `if/else` block in Rust is an **expression** (capable of returning a value), you write this instead:

```rust
let score = 85;

// JS / Java: const status = score >= 50 ? "Pass" : "Fail";
// Rust:
let status = if score >= 50 { "Pass" } else { "Fail" };
```

---

## 6. Bitwise Operators

Operate directly on individual binary bits of integers (`u8`, `u32`, `i32`...):

| Operator | Name        | Description                                                | Binary Example     |        Result         |
| :------: | :---------- | :--------------------------------------------------------- | :----------------- | :-------------------: |
| **`&`**  | Bitwise AND | `1` if both bits are `1`                                   | `0b1100 & 0b1010`  |     `0b1000` (8)      |
| **`\|`** | Bitwise OR  | `1` if at least one bit is `1`                             | `0b1100 \| 0b1010` |     `0b1110` (14)     |
| **`^`**  | Bitwise XOR | `1` if the two bits differ                                 | `0b1100 ^ 0b1010`  |     `0b0110` (6)      |
| **`!`**  | Bitwise NOT | Flips all bits (`0` becomes `1`, `1` becomes `0`)          | `!0b0000_1111u8`   | `0b1111_0000u8` (240) |
| **`<<`** | Shift left  | Shifts bits left, padding with `0`s (multiplies by $2^n$)  | `1u8 << 3`         |          `8`          |
| **`>>`** | Shift right | Shifts bits right (divides by $2^n$)                       | `16u8 >> 2`        |          `4`          |

> **Special Notes:**
>
> 1. In C/Java/JS, bitwise NOT uses `~` (`~x`). In Rust, **use `!`** (`!x`).
> 2. `^` is **XOR**, not exponentiation.

---

## 7. Range Operators

Rust provides concise syntax for creating value ranges (used in `for` loops, array/slice slicing, or pattern matching):

| Syntax            | Name                 | Mathematical Meaning                  | Real-World Example                                |
| :---------------- | :------------------- | :------------------------------------ | :------------------------------------------------ |
| **`start..end`**  | Half-open (Exclusive)| $start \le x < end$ (excludes `end`)  | `for i in 1..5` (runs 1, 2, 3, 4)                 |
| **`start..=end`** | Closed (Inclusive)   | $start \le x \le end$ (includes `end`)| `for i in 1..=5` (runs 1, 2, 3, 4, 5)             |
| **`start..`**     | From `start` onward  | $x \ge start$                         | `&arr[2..]` (elements from index 2 to the end)    |
| **`..end`**       | Start up to `end`    | $x < end$                             | `&arr[..3]` (first 3 elements: indices 0, 1, 2)   |
| **`..=end`**      | Start through `end`  | $x \le end$                           | `&arr[..=3]` (indices 0, 1, 2, 3)                 |
| **`..`**          | Full range           | All elements                          | `&arr[..]` (borrow the whole array as a slice)    |

### Usage in Pattern Matching:

```rust
let age: u8 = 16;
let category = match age {
    0..=12 => "Child",
    13..=19 => "Teenager",
    20..=59 => "Adult",
    _ => "Senior",
};
```

---

## 8. Borrow & Dereference Operators

These operators define Rust's identity around Ownership and memory safety:

| Operator   | Name                              | Meaning                                                                             | Example           |
| :--------: | :-------------------------------- | :---------------------------------------------------------------------------------- | :---------------- |
|  **`&`**   | Shared (Immutable) Borrow         | Creates a read-only reference to a value without transferring ownership             | `let r = &x;`     |
| **`&mut`** | Exclusive (Mutable) Borrow        | Creates an exclusive reference allowing mutation of the original value              | `let r = &mut x;` |
|  **`*`**   | Dereference                       | Directly accesses the value at the memory address pointed to by a pointer/reference | `*r += 1;`        |

### Example of `&` and `*`:

```rust
let mut number = 42;
let ref_num = &mut number; // ref_num is an &mut i32 reference pointing to number

*ref_num += 10;            // Use * to read/write the underlying memory value
println!("{number}");      // Prints 52
```

### Automatic Dereferencing (Deref Coercion):

When you call a method using the dot operator `.`, Rust **automatically inserts `&`, `&mut`, or `*`** to match the method's receiver signature. You never have to write `(*user).name` like in C (`user->name`):

```rust
let s = String::from("hello");
let len = s.len(); // Rust automatically borrows &s when calling .len(&self)
```

---

## 9. Error Handling, Pattern Matching & Flow Operators

### 9.1. The `?` Operator (Error Propagation / Unwrap or Return)

The most powerful operator for error handling in Rust:

- If `Ok(val)` or `Some(val)`: extracts `val` and continues execution.
- If `Err(e)` or `None`: **immediately `return`s that error from the current function**.

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_username() -> Result<String, io::Error> {
    let mut file = File::open("username.txt")?; // On Err, returns Err right here!
    let mut s = String::new();
    file.read_to_string(&mut s)?;               // On Err, returns Err!
    Ok(s)                                       // On success: wrap in Ok
}
```

### 9.2. The Underscore `_` (Wildcard Pattern / Ignore)

- Ignore an unused variable (so the compiler doesn't warn): `let _x = 5;` or `let _ = calculate();`.
- Default catch-all branch in `match`:
  ```rust
  match number {
      1 => println!("One"),
      2 => println!("Two"),
      _ => println!("Other number"), // Matches all remaining cases (like `default` in switch)
  }
  ```

### 9.3. The `@` Operator (Subpattern Binding)

Simultaneously tests a pattern condition and binds the matched value to a variable:

```rust
let msg_id = 5;

match msg_id {
    id @ 1..=10 => println!("Low-priority group ID: {id}"),
    id @ 11..=100 => println!("Medium-priority group ID: {id}"),
    _ => println!("Other ID"),
}
```

---

## 10. The `as` Casting Operator

Used to cast between **primitive data types**:

```rust
let a: i32 = 100;
let b: f64 = a as f64;      // i32 -> f64 (safe)
let c: u8 = 65;
let ch: char = c as char;   // u8 -> char ('A')
```

### Danger Warning When Using `as`:

`as` performs a raw cast (*truncating / sign extension*). If casting from a larger integer type to a smaller one overflows, it **silently truncates the upper bits WITHOUT panicking**:

```rust
let big: i32 = 300;
let small = big as u8; // 300 % 256 = 44 (silent data loss!)
```

> **Recommendation:** For safe conversions:
>
> - Use `.into()` when converting from a smaller type to a larger type guaranteed to fit (`i32` -> `i64`).
> - Use `TryFrom` / `TryInto` when conversion might overflow (returns `Result`).

---

## 11. Operator Precedence

Ordered from **highest precedence** (evaluated first) to **lowest precedence** (evaluated last):

|  Precedence Level  | Operator Category                      | Specific Operators                                |
| :----------------: | :------------------------------------- | :------------------------------------------------ |
|  **1 (Highest)**   | Paths, Calls, Indexing, Fields, Try    | `::`, `()`, `[]`, `.`, `?`                        |
|       **2**        | Unary Operators                        | `!`, `-` (negation), `*` (deref), `&`, `&mut`     |
|       **3**        | Type Casting                           | `as`                                              |
|       **4**        | Multiplication, Division, Remainder    | `*`, `/`, `%`                                     |
|       **5**        | Addition, Subtraction                  | `+`, `-`                                          |
|       **6**        | Bit Shifts                             | `<<`, `>>`                                        |
|       **7**        | Bitwise AND                            | `&`                                               |
|       **8**        | Bitwise XOR                            | `^`                                               |
|       **9**        | Bitwise OR                             | `\|`                                              |
|       **10**       | Comparisons & Equality                 | `==`, `!=`, `<`, `>`, `<=`, `>=`                  |
|       **11**       | Logical AND                            | `&&`                                              |
|       **12**       | Logical OR                             | `\|\|`                                            |
|       **13**       | Ranges                                 | `..`, `..=`                                       |
|  **14 (Lowest)**   | Assignment & Compound Assignment       | `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `\|=`... |

> **Practical Tip:** Instead of straining your memory over whether `&`, `^`, `|`, or `+` runs first, **always use parentheses `(...)`** in complex expressions. Your code will be both clearer and 100% unambiguous.

---

## 12. Advanced: Operator Overloading with `std::ops`

In Rust, operators aren't compiler magic — they are directly wired to **standard Traits** in the `std::ops` module. You can overload operators for your own `struct` by implementing the corresponding trait:

|   Operator    | Corresponding Trait (`std::ops`) | Method                                   |
| :-----------: | :------------------------------- | :--------------------------------------- |
|      `+`      | `Add`                            | `fn add(self, rhs: Rhs) -> Output`       |
|      `-`      | `Sub`                            | `fn sub(self, rhs: Rhs) -> Output`       |
|      `*`      | `Mul`                            | `fn mul(self, rhs: Rhs) -> Output`       |
|      `/`      | `Div`                            | `fn div(self, rhs: Rhs) -> Output`       |
|      `%`      | `Rem`                            | `fn rem(self, rhs: Rhs) -> Output`       |
|      `!`      | `Not`                            | `fn not(self) -> Output`                 |
| `-` (negate)  | `Neg`                            | `fn neg(self) -> Output`                 |
|     `+=`      | `AddAssign`                      | `fn add_assign(&mut self, rhs: Rhs)`     |
|     `[]`      | `Index`, `IndexMut`              | `fn index(&self, index: Idx) -> &Output` |
|     `==`      | `PartialEq` (`std::cmp`)         | `fn eq(&self, other: &Self) -> bool`     |
|      `<`      | `PartialOrd` (`std::cmp`)        | `fn partial_cmp(...)`                    |

### Example: Adding two `Point` coordinates using `+`:

```rust
use std::ops::Add;

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 3, y: 4 };
    let p3 = p1 + p2; // Invokes the + operator directly
    println!("{:?}", p3); // Point { x: 4, y: 6 }
}
```

---

## Quick Pocket Summary

1. **No `++`, `--`** $\rightarrow$ Use `+= 1`, `-= 1`.
2. **No implicit casting** $\rightarrow$ Operands must have the exact same type to compute or compare.
3. **Assignment `=` returns `()`** $\rightarrow$ You cannot assign inside an `if` condition.
4. **No truthy / falsy** $\rightarrow$ `if` conditions must strictly be `bool`.
5. **No ternary operator `? :`** $\rightarrow$ Use `let x = if cond { a } else { b };`.
6. **No implicit `null` or `?.`** $\rightarrow$ Use `Option<T>` and the `?` operator.
7. **Bitwise NOT uses `!`, not `~`**. The `^` character is **XOR**, not exponentiation.
