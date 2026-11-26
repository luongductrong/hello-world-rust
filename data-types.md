# Detailed Guide to Data Types in Rust

> **Language:** English | [Tiếng Việt](./data-types.vi.md)

This document helps you understand the meaning of the **bit numbers** behind data types (`i32`, `u64`, `f64`, etc.), how Rust handles **integer overflow**, and practical rules for choosing data types without **worrying about wasting memory or overflowing**.

---

## 1. Quick Answers to 2 Core Questions

### Does the number after `i`, `u`, `f` represent the number of bits?
**100% Yes.** The trailing number is the **total number of bits** that the data type occupies in memory (remember the conversion: **1 byte = 8 bits**).

- **`i`** (*signed integer*): stores negative numbers, `0`, and positive numbers. Because **1 bit is used for the sign** (using *two's complement*), the range of `iN` is from $-2^{N-1}$ to $2^{N-1} - 1$.
- **`u`** (*unsigned integer*): only stores numbers $\ge 0$. All $N$ bits are used for the value, doubling the positive range: from $0$ to $2^N - 1$.
- **`f`** (*floating-point* — IEEE 754 standard): more bits provide higher **precision (significant digits)** and a wider value range.

### Should you worry that "choosing too small will overflow, choosing too large will waste memory"?
Short summary:
1. **Don't over-worry about memory usage for individual variables:** An `i64` takes 8 bytes and an `i32` takes 4 bytes — a **4-byte** difference is practically zero compared to modern RAM (gigabytes). Moreover, 64-bit CPUs process both `i32` and `i64` very fast. You only need to shrink data types (`u8`, `u16`, `f32`, etc.) when storing **arrays of millions of elements**, graphics/AI data, or binary protocols.
2. **Overflow in Rust is much safer than in C and Java:** Rust does not silently corrupt memory like C or silently wrap around without warning like Java in dev mode. Rust's compiler and runtime provide overflow detection and explicit methods to handle overflow (details in Section 3).

---

## 2. Numeric Types Reference Tables

### 2.1. Signed Integers (`i`)

| Type | Bits | Bytes | Minimum (`MIN`) | Maximum (`MAX`) | Easy Mental Anchor | C / Java / TS Equivalent |
| :--- | :---: | :---: | :--- | :--- | :--- | :--- |
| **`i8`** | 8 | 1 | `-128` | `127` | Roughly ±100 | `int8_t` (C) / `byte` (Java) |
| **`i16`** | 16 | 2 | `-32_768` | `32_767` | Roughly ±32 thousand | `int16_t` (C) / `short` (Java) |
| **`i32`** *(default)* | 32 | 4 | `-2_147_483_648` | `2_147_483_647` | **Roughly ±2.14 billion** | `int32_t` (C) / `int` (Java) |
| **`i64`** | 64 | 8 | `-9_223_372_036_854_775_808` | `9_223_372_036_854_775_807` | **Roughly ±9.22 quintillion** ($\approx 9.22 \times 10^{18}$) | `int64_t` (C) / `long` (Java) |
| **`i128`** | 128 | 16 | $\approx -1.7 \times 10^{38}$ | $\approx +1.7 \times 10^{38}$ | Huge (39 digits) | `__int128` (GCC) |
| **`isize`** | 32 or 64 | 4 or 8 | Depends on CPU architecture (64-bit matches `i64`) | Depends on CPU architecture | Pointer difference / offset | `ptrdiff_t` / `ssize_t` (C) |

> **Interesting comparison with JavaScript/TypeScript:** JS's `number` type is an `f64` float, which can only represent integers **with unit precision** up to $2^{53} - 1 \approx 9\text{ quadrillion}$ (`Number.MAX_SAFE_INTEGER`). Meanwhile, Rust's `i64` stores exact integers up to over **9.22 quintillion** (~1,024 times larger!).

---

### 2.2. Unsigned Integers (`u`)

| Type | Bits | Bytes | Range (`MIN` → `MAX`) | Easy Mental Anchor | Common Use Cases |
| :--- | :---: | :---: | :--- | :--- | :--- |
| **`u8`** | 8 | 1 | `0` → `255` | 1 raw byte | ASCII characters, RGB colors (`0..=255`), binary data (`Vec<u8>`) |
| **`u16`** | 16 | 2 | `0` → `65_535` | Roughly 65 thousand | Network ports (`0..=65535`), 16-bit audio data |
| **`u32`** | 32 | 4 | `0` → `4_294_967_295` | **Roughly 4.29 billion** | Unicode scalar values (code points), medium sizes, non-negative counts |
| **`u64`** | 64 | 8 | `0` → `18_446_744_073_709_551_615` | **Roughly 18.4 quintillion** | Large auto-increment IDs, nanosecond timestamps, file sizes, hashes |
| **`u128`** | 128 | 16 | `0` → `340_282_366_920_938_463_463_374_607_431_768_211_455` | Roughly $3.4 \times 10^{38}$ | UUIDs (128-bit), cryptography, big-integer math |
| **`usize`** | 32 or 64 | 4 or 8 | On 64-bit machines: matches `u64` | Memory address size | **Array/Vec indexing (`arr[i]`)**, `.len()`, memory sizes (`size_t` in C) |

> **Special note on `usize`:** In Rust, array indices **must be `usize`** (`arr[0usize]`); you cannot directly use `i32` or `u32` as an index like in C/Java/JS. This is because `usize` always matches the CPU's memory address size (4 bytes on 32-bit systems, 8 bytes on 64-bit systems).

---

### 2.3. Floating-Point Numbers (`f32` and `f64`)

| Type | Bits | Bytes | Precision | Value Range | C / Java / TS Equivalent |
| :--- | :---: | :---: | :--- | :--- | :--- |
| **`f32`** | 32 | 4 | ~6–7 significant decimal digits | $\pm 3.4 \times 10^{38}$ | `float` (C / Java) |
| **`f64`** *(default)* | 64 | 8 | ~15–17 significant decimal digits | $\pm 1.79 \times 10^{308}$ | `double` (C / Java), `number` (JS/TS) |

- **Default to `f64`:** On modern 64-bit CPUs, `f64` computation speed is nearly identical to `f32`, while offering much higher precision.
- **When to use `f32`?** 3D games, graphics (GPUs favor `f32`), or AI/Machine Learning (millions of weights — cuts RAM/VRAM usage in half).
- **Shared caveat for `f32` and `f64`:** Because they are stored in binary using IEEE 754, both suffer from rounding errors (`0.1 + 0.2 == 0.30000000000000004`, just like JS/Java/C). **Never use `f32`/`f64` for money/currency** that requires exact precision — store integers in the smallest unit (like `i64` in cents or VND) or use a dedicated crate like `rust_decimal`.

---

### 2.4. Tips for Writing Readable & Explicitly Typed Numbers in Rust

Rust allows underscores `_` anywhere inside a number literal for readability, and type suffixes directly at the end of a number:

```rust
let budget: i64 = 1_500_000_000; // 1.5 billion, super readable
let port = 8080u16;               // Type suffix: port automatically has type u16
let fee = 10_000_i64;             // You can place _ before the type name
let hex = 0xff_ec_de_5e_u32;      // Hexadecimal
let bin = 0b1111_0000u8;          // Binary
let oct = 0o755u16;               // Octal
let byte_char = b'A';             // Byte literal, automatically has type u8 (= 65)
```

---

## 3. How Does Integer Overflow Work in Rust?

Suppose you use `u8` (maximum `255`) and add enough to produce `256`:

1. **When assigning an out-of-range constant:** The compiler fails **at compile time** and refuses to build.
   ```rust
   let x: u8 = 300; // Compile error: literal out of range for `u8`
   ```
2. **At runtime in Debug mode** (`cargo run`, `cargo test`):
   - If an operation overflows at runtime, Rust will **panic (immediately halt the program)** with a clear error message: `attempt to add with overflow`.
   - This helps you catch bugs early during development, instead of silently miscalculating like Java or corrupting memory like C.
3. **At runtime in Release mode** (`cargo build --release`, `cargo run --release`):
   - For maximum performance (avoiding overflow check instructions after every addition), Rust **does not panic**, and instead performs **two's complement wrapping**: `255u8 + 1` wraps around to `0`, and `127i8 + 1` wraps around to `-128`.

### Most Common Beginner Trap: "Underflow" with `u` Types
Don't pick `u32` or `u64` just because *"this number is non-negative in real life"* if you ever perform **subtraction** on it:

```rust
let apples: u32 = 5;
let eaten: u32 = 10;
let left = apples - eaten; // PANIC in debug! (or becomes 4_294_967_291 in release!)
```
If subtraction can go negative, use `i32` / `i64` or use the safe methods below.

### 4 Explicit Overflow-Control Method Families in Rust
If an arithmetic operation **has any risk of overflowing** (even in release builds), don't use plain `+`, `-`, `*` — use one of the 4 method families built into every integer type:

| Method Family | Behavior on Overflow | Return Type | Real-World Example |
| :--- | :--- | :--- | :--- |
| **`checked_*`** (`checked_add`, `checked_sub`...) | Returns `None` on overflow, `Some(val)` if valid | `Option<T>` | Calculating money / adding user-entered points, returning an error if too large |
| **`saturating_*`** (`saturating_add`, `saturating_sub`...) | Clamps at **`MAX` or `MIN`** when hitting the ceiling/floor | `T` | Game character HP: `hp.saturating_sub(damage)` bottoms out at `0`, never negative |
| **`wrapping_*`** (`wrapping_add`, `wrapping_mul`...) | Intentionally wraps around (never panics in debug or release) | `T` | Hashing algorithms, cryptography, bitwise graphics |
| **`overflowing_*`** (`overflowing_add`...) | Returns the wrapped value **along with a boolean flag indicating overflow** | `(T, bool)` | When you need to know whether a carry/borrow overflow occurred |

```rust
let hp: u8 = 20;
let hp_after_hit = hp.saturating_sub(50); // = 0 (no panic!)

let max_u8: u8 = 250;
match max_u8.checked_add(10) {
    Some(val) => println!("Result: {val}"),
    None => println!("Integer overflow!"), // Takes this branch
}
```

---

## 4. Clearing Up the "Memory Waste" Worry: When to Pick Small vs Large Types?

### The Truth About RAM and Performance
- **Local variables / Function parameters / Regular struct fields:** The difference between `u8` (1 byte) and `i64` (8 bytes) is **7 bytes**. With modern RAM (measured in billions of bytes), saving 7 bytes across a few dozen variables is **meaningless**, and may even clutter your code with constant type conversions.
- **Alignment & Padding:** CPUs read memory most efficiently in multiples of 4 or 8 bytes. If you create a `struct` with one `u8` field and one `u64` field, the total size of that struct is still **16 bytes** (Rust inserts 7 bytes of empty padding), not 9 bytes! So using a standalone `u8` may not save a single byte.

### When Do You ACTUALLY Need to Shrink Data Types?
1. **Large-scale repeated data:** For instance, an array of 10 million elements (`Vec<u8>` takes ~10 MB, whereas `Vec<i64>` takes ~80 MB — a 70 MB difference that significantly impacts the CPU cache!).
2. **Reading/writing binary files, network packets, or embedded hardware:** You must match the specification bit-for-bit (16-bit header uses `u16`, IPv4 uses `[u8; 4]`).

### Practical Type Selection Cheat Sheet

| Your Need | Which Type? | Why |
| :--- | :--- | :--- |
| Normal integers (age, small counts, general math) | **`i32`** | Rust's default integer type; ±2.1 billion is more than enough for most cases |
| Numbers that may exceed 2 billion (large totals, timestamps, large sizes, IDs) | **`i64`** (or **`u64`**) | Safe up to ~9.2 quintillion, runs natively on 64-bit CPUs |
| Array indices, collection lengths, size-based loops | **`usize`** | Required by Rust to index slices, `Vec`, and arrays |
| Floating-point numbers (scores, coordinates, measurements, scientific math) | **`f64`** | Rust's default float; twice as precise as `f32` at comparable speed |
| 3D graphics, game vectors, AI weights needing 50% RAM savings | **`f32`** | Half the size of `f64`, great compatibility with GPUs / SIMD |
| Raw byte data, colors `0..=255`, ASCII characters | **`u8`** | Compact 1 byte, standard for buffers and streams |
| Network ports, years/small IDs in large data structures | **`u16`** | Fits `0..=65535` cleanly |
| True/false values | **`bool`** | Only `true` or `false` (1 byte) |

---

## 5. Type Casting & Conversion

Unlike JS (which coerces types unpredictably) or C/Java (which implicitly widen `int` to `long`/`double`), **Rust never performs implicit type coercion** between different numeric types. Even adding an `i32` and an `i64` is rejected by the compiler!

There are 3 ways to convert types in Rust, ranked from safest to least safe:

### Method 1: `From` / `Into` — 100% Safe (smaller → larger)
Only compiles when it is guaranteed **never to lose data**:
```rust
let a: i32 = 100;
let b: i64 = i64::from(a); // Or: let b: i64 = a.into();
// i32::from(b) -> COMPILE ERROR! Because i64 may be larger than i32.
```

### Method 2: `TryFrom` / `TryInto` — Safe with Runtime Check (larger → smaller or `i` ↔ `u`)
Returns a `Result` so you can handle overflow if the value doesn't fit:
```rust
let big: i64 = 50_000;
let small: Result<i16, _> = i16::try_from(big); // Err(...) because 50_000 > 32_767
```

### Method 3: The `as` Keyword — Force Cast (watch out for data loss!)
Works like `(int)` in C/Java: **does not panic, but can truncate bits or drop the fractional part**:
```rust
let pi: f64 = 3.99;
let truncated = pi as i32; // = 3 (fractional part dropped)

let large: i32 = 300;
let byte = large as u8;    // = 44 (because 300 % 256 = 44, silent data loss!)
```
> **Rule of thumb:** Only use `as` when you are **certain the value fits in the target range** (e.g., `let x: usize = 5; x as u64`), or when you intentionally want bit truncation. When converting external/user input, prefer `try_from` / `try_into`.

---

## 6. Quick Summary of Rust's Remaining Data Types

Beyond the numeric types above, the full picture of Rust's basic data types includes:

### 6.1. Other Scalar Types
- **`bool`** (`1 byte`): only accepts `true` or `false`. Rust does not treat `0`/`1` or empty strings as booleans.
- **`char`** (`4 bytes`): stores **1 Unicode Scalar Value** in single quotes (`'a'`, `'ế'`, `'🦀'`).
  - *Note:* `char` in C is 1 byte, and in Java it is 2 bytes (UTF-16), whereas in Rust it is always **4 bytes** (UTF-32 for individual characters), so any emoji or accented Vietnamese character fits in a single `char`.

### 6.2. Compound Types — Fixed Size on the Stack
- **Tuple `(T1, T2, ...)`:** Groups multiple values that can have **different types**:
  ```rust
  let user: (&str, u8, bool) = ("An", 25, true);
  let name = user.0;           // Access via dot + index
  let (n, age, active) = user; // Destructuring
  ```
  - **Unit type `()`:** The empty tuple `()`, taking **0 bytes** in memory! This is the default return type for functions that don't return a value (equivalent to `void` in Java/C).
- **Array `[T; N]`:** An array with a **fixed length known at compile time**, where all elements share type `T`, stored on the Stack:
  ```rust
  let rgb: [u8; 3] = [255, 128, 0]; // Takes exactly 3 * 1 = 3 bytes
  let zeros = [0i32; 5];            // Array of 5 zeros (20 bytes)
  ```

### 6.3. Dynamic Types (Heap-Allocated — covered deeply in Stages 2–4)
- **`Vec<T>`:** Growable array at runtime (equivalent to `Array` in JS / `ArrayList<T>` in Java).
- **Strings (`String` and `&str`):**
  - `&str`: borrowed *string slice*, commonly used for string literals like `"hello"`.
  - `String`: heap-owned string that can grow or shrink.
  - Both are **UTF-8** encoded (ASCII characters take 1 byte, accented Vietnamese characters take 2–3 bytes, emojis take 4 bytes — which is why in Rust you **cannot** index characters with `s[0]` like an array!).

---

## 7. Tip: Verify Sizes & Limits Yourself with Rust Code

Whenever you forget how many bytes a type takes or what its Min/Max values are, you can type this quick snippet into Rust to check for yourself:

```rust
use std::mem::size_of;

fn check_types() {
    println!("i32: {} bytes | MIN = {} | MAX = {}", size_of::<i32>(), i32::MIN, i32::MAX);
    println!("i64: {} bytes | MIN = {} | MAX = {}", size_of::<i64>(), i64::MIN, i64::MAX);
    println!("usize: {} bytes | MAX = {}", size_of::<usize>(), usize::MAX);
    println!("char: {} bytes | bool: {} byte | (): {} bytes",
        size_of::<char>(), size_of::<bool>(), size_of::<()>()
    );
}
```
