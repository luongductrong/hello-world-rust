# Rust Through the Lens of JS/TS: Looks Familiar... Until the "Sharp Turns"

> **Language:** English | [Tiếng Việt](./rust-vs-js-ts.vi.md)

> A comparison guide for developers with a solid **JavaScript / TypeScript** background transitioning to **Rust**.
>
> Rust borrows many modern ideas (functional style, type inference, pattern matching, closures, async/await...), so on the surface a lot of things look **surprisingly familiar**. Under the hood, however, Rust plays by **no Garbage Collector (GC) & compile-time memory safety** rules.
>
> Each section below follows the exact formula: **How it looks like JS/TS → "But..." in Rust you have to do it this way.**
>
> *(See also the detailed breakdown of numeric types, overflow, and casting in [data-types.md](./data-types.md), and the hands-on roadmap notes in [note.md](./note.md)).*

---

## Table of Contents

1. [Passing Functions as Arguments: Callbacks and Closures](#1-passing-functions-as-arguments-callbacks-and-closures)
2. [Array Processing Chains: map, filter, find](#2-array-processing-chains-map-filter-find)
3. [Immutable Variables: let in Rust vs const in JS](#3-immutable-variables-let-in-rust-vs-const-in-js)
4. [Destructuring, Shorthand, and Struct Update](#4-destructuring-shorthand-and-struct-update)
5. [Discriminated Unions and enum with match](#5-discriminated-unions-and-enum-with-match)
6. [Absent Values: null, undefined, and Option](#6-absent-values-null-undefined-and-option)
7. [Behavioral Contracts: interface, class vs trait, struct](#7-behavioral-contracts-interface-class-vs-trait-struct)
8. [Error Handling: try catch and Result](#8-error-handling-try-catch-and-result)
9. [Ternary Operator, Question Mark, and Expression-Oriented Thinking](#9-ternary-operator-question-mark-and-expression-oriented-thinking)
10. [Strings: string vs String, str](#10-strings-string-vs-string-str)
11. [Modules and Package Management: npm and Cargo](#11-modules-and-package-management-npm-and-cargo)
12. [Asynchronous Programming: async await and Multithreading](#12-asynchronous-programming-async-await-and-multithreading)
13. [Quick Cheat Sheet: JS/TS to Rust](#13-quick-cheat-sheet-jsts-to-rust)

---

## 1. Passing Functions as Arguments: Callbacks and Closures

### Like JS/TS
Rust supports **First-class functions** and **Closures** (anonymous functions, equivalent to `=>` arrow functions in JS):
- Concise syntax, automatic type inference, and ability to **capture** variables from the outer scope.
- You can pass an existing function name (`fn`) directly or write an inline closure as a callback:

```ts
// TypeScript
const double = (x: number) => x * 2;
const nums = [1, 2, 3];
const found = nums.find((x) => x > 1);
const doubled = nums.map(double);
```

```rust
// Rust
fn double(x: i32) -> i32 {
    x * 2
}

let nums = [1, 2, 3];
let found = nums.iter().find(|&&x| x > 1); // Use |x| instead of (x) =>
let doubled: Vec<i32> = nums.iter().copied().map(double).collect();
```

---

### BUT...

In JS/TS, every function has a single uniform type concept like `(x: number) => number`. In Rust, **NO** — because there is no GC keeping outer variables alive, the compiler must know exactly **how the callback touches outer variables**.

#### Difference 1: No single universal closure type — choose `fn(...)` or one of 3 traits: `Fn` / `FnMut` / `FnOnce`

Every closure you write in Rust actually compiles into a **unique anonymous struct** holding the variables it captured. Therefore, when writing a function that accepts a callback, you cannot write `cb: |i32| -> i32`; you must choose one of two approaches:

1. **Function Pointer (`fn(i32) -> i32` — lowercase `fn`):**
   - Works for regular functions (`fn double(x: i32) -> i32`) and **closures that capture ZERO outer variables**.
   - **Strictly forbids** closures that touch any outer variable:
     ```rust
     fn apply(x: i32, f: fn(i32) -> i32) -> i32 {
         f(x)
     }

     let k = 10;
     apply(5, |x| x + 1); // OK: captures no outer variables
     // apply(5, |x| x + k); // COMPILE ERROR! Captures `k`, cannot coerce to `fn`
     ```

2. **The 3 Closure Traits (`Fn`, `FnMut`, `FnOnce`) — used via `impl ...` or Generic `<F: ...>`:**
   This is what accepts every kind of callback (both regular functions and closures that capture outer variables), split into **3 levels of capability**:

   | Trait | What does the callback do to outer variables? | How many times can it be called? | Example Use Cases |
   | :--- | :--- | :--- | :--- |
   | **`Fn`** | Only **reads (`&`)** or captures nothing | Unlimited times (even concurrently) | Validation, pure transformations |
   | **`FnMut`** | **Mutates (`&mut`)** outer variables | Multiple times sequentially (var holding cb must be `mut`) | `.map()`, `.filter()`, `.for_each()` (updating `count += 1`) |
   | **`FnOnce`** | Can **Move (consume)** outer variables inward and drop them | **At most once** | `.unwrap_or_else(|| ...)` (runs at most 1 time) |

   ```rust
   // 1. Called only once -> prefer FnOnce (most permissive for callers)
   fn run_once(cb: impl FnOnce()) {
       cb();
   }

   // 2. Called multiple times and allows callback to mutate outer state -> FnMut
   fn run_three_times(mut cb: impl FnMut(i32)) {
       for i in 1..=3 {
           cb(i);
       }
   }

   // 3. Read-only callback (cannot mutate outer state) -> Fn
   fn transform_all(nums: &[i32], cb: impl Fn(i32) -> i32) -> Vec<i32> {
       nums.iter().map(|&x| cb(x)).collect()
   }
   ```

   **Subtrait hierarchy:** `Fn` ⊂ `FnMut` ⊂ `FnOnce`.
   - An `Fn` closure works anywhere `Fn`, `FnMut`, or `FnOnce` is required.
   - A parameter requiring `Fn` will **reject** closures that do `count += 1` (needs `FnMut`) or `drop(name)` (needs `FnOnce`).

#### Difference 2: Capturing by Ownership/Borrowing — use `move` when returning a closure

In JS, returning a function from a function (factories / currying) is effortless because the GC keeps `base` alive forever:
```js
const makeAdder = (base) => (x) => base + x;
```

In Rust, by default the compiler only lets the closure **borrow (`&`)** `base`. If you return the closure from `make_adder`, `base` gets dropped as soon as `make_adder` exits → dangling reference! So you must:
1. Prefix the closure with **`move`** to transfer ownership (or copy the value) directly into the closure.
2. Write the return type as **`impl Fn(...) -> ...`** (or `Box<dyn Fn(...)>` if returning different closure types across `if/else` branches).

```rust
fn make_adder(base: i32) -> impl Fn(i32) -> i32 {
    move |x| base + x // `move` packs `base` inside the closure so it outlives the function
}
```

#### Difference 3: You cannot put different closures into the same `Vec` like in JS

- **JS:** `const handlers = [() => log("A"), () => count++];` — dead simple.
- **Rust:** Because each closure has its own unique anonymous type with a different size, a `Vec` cannot directly hold two different types. To store an array of callbacks (like event listeners), wrap them in a **Trait Object** on the Heap:
  ```rust
  let handlers: Vec<Box<dyn Fn()>> = vec![
      Box::new(|| println!("Handler 1")),
      Box::new(|| println!("Handler 2")),
  ];
  ```

#### Difference 4: Closures infer types, but get "locked in" on the very first call

```ts
// TS: polymorphic generic function
const identity = <T>(x: T): T => x;
identity(1);
identity("hello"); // OK
```

```rust
// Rust: looks similar, but is NOT generic
let identity = |x| x;
let a = identity(1);
// let b = identity("hello"); // COMPILE ERROR! The type of `x` was locked to an integer on the line above
```

---

## 2. Array Processing Chains: map, filter, find

### Like JS/TS
Rust has the full functional toolkit on Iterators: `.map()`, `.filter()`, `.find()`, `.any()`, `.all()`, `.fold()` (like `.reduce()`), `.enumerate()` (yields `(i, item)`).

### BUT...

1. **JS runs eagerly & allocates intermediate arrays vs. Rust is Lazy & zero intermediate allocations:**
   - **JS:** `arr.filter(...).map(...)` runs the loop immediately in `.filter()` to create **1 new Heap array**, then runs `.map()` to create **another new array**.
   - **Rust:** `vec.iter().filter(...).map(...)` **does nothing yet**! It merely assembles a processing pipeline (*lazy iterator*). Only when you invoke a *consumer* like `.collect::<Vec<_>>()`, `.sum()`, `.count()`, or loop with `for` does Rust execute a **single fused loop** for the entire chain (*zero-cost abstraction*).

2. **You must explicitly choose 1 of 3 ways to open an iterator:**
   - JS only has one way to iterate over element references.
   - Rust forces you to state your intent upfront:
     - `.iter()` → yields `&T` (read-only, keeps original array/`Vec` intact).
     - `.iter_mut()` → yields `&mut T` (mutates elements in place).
     - `.into_iter()` → **Moves** each `T` out (consumes the `Vec`, making the original unavailable afterward).

3. **The confusing `&&x` syntax in `.filter()`:**
   Because `nums.iter()` yields `&i32`, and `.filter()` lends the callback an extra layer of `&Item`, the parameter of `.filter()` becomes `&&i32`!
   - Clean fixes for `Copy` types (numbers, `bool`, `char`): call `.copied()` first, or destructure `&` right in the parameter:
     ```rust
     let nums = [1, 2, 3, 4];
     // Approach 1: use .copied() to keep it comfortable like JS
     let evens: Vec<i32> = nums.iter().copied().filter(|x| x % 2 == 0).map(|x| x * 2).collect();

     // Approach 2: peel off & directly
     let evens2: Vec<i32> = nums.iter().filter(|&&x| x % 2 == 0).map(|&x| x * 2).collect();
     ```

---

## 3. Immutable Variables: let in Rust vs const in JS

### Like JS/TS
Both have block scope `{ ... }` and encourage non-reassignable bindings by default (`const` in JS ↔ `let` in Rust).

### BUT...

1. **Shallow immutability (JS `const`) vs. Deep immutability (Rust `let`):**
   - **JS:** `const` only locks the **variable binding** from pointing to a different object; the internals can still be mutated freely:
     ```js
     const user = { name: "An" };
     user.name = "Binh"; // Valid!
     const arr = [1, 2];
     arr.push(3);        // Valid!
     ```
   - **Rust:** `let user = ...;` locks **all the data** owned by `user`. You cannot mutate fields or `.push()` onto a `Vec` unless the binding is marked `mut` (`let mut`).

2. **`const` in Rust is NOT JS's `const`:**
   - **JS:** `const data = await fetchUser();` — computed normally at runtime.
   - **Rust:** `let` is the equivalent of everyday JS `const`. Meanwhile, Rust's `const` is a **compile-time constant**, conventionally written in UPPERCASE, requiring an explicit type annotation, and forbidden from holding runtime-computed values:
     ```rust
     const MAX_RETRY: u32 = 3;
     ```

3. **Shadowing (Redeclaring with the same name):**
   - **JS/TS:** Redeclaring `const x` or `let x` in the same scope is a **SyntaxError**.
   - **Rust:** `let x = "42"; let x: i32 = x.parse().unwrap();` is **100% valid** and strongly idiomatic for reusing a variable name across type transformations (avoiding `rawInput`, `trimmedInput`, `parsedInput`...).

---

## 4. Destructuring, Shorthand, and Struct Update

### Like JS/TS
Struct/object destructuring and shorthand syntax look practically like twins:
- Field shorthand: `User { id, name }` ↔ `{ id, name }`.
- Destructuring: `let User { id, name } = user;` ↔ `const { id, name } = user;`.
- Updating remaining fields: `User { active: false, ..u1 }` ↔ `{ ...u1, active: false }`.

### BUT...

1. **`..u1` can "carve up" the old variable (Partial Move):**
   - **JS:** `{ ...u1, active: false }` creates a new object; object/string properties are shallow-copied by reference, leaving `u1` completely usable.
   - **Rust:** Non-`Copy` fields (like `String`, `Vec`) inside `u1` are **Moved** into `u2`! After that line, `u1` becomes *partially moved*: `Copy` fields like `u1.id` remain readable, while `u1.name` and `u1` as a whole can no longer be used (unless you manually `.clone()` those fields).
   ```rust
   let u1 = User { id: 1, name: String::from("An"), active: true };
   let u2 = User { active: false, ..u1 };
   // println!("{}", u1.name); // COMPILE ERROR: `u1.name` was Moved into `u2`!
   println!("{}", u1.id);      // OK because `u32` is `Copy`
   ```

2. **The order of `..` is the exact opposite of JS `...`:**
   - **JS:** To override `active`, `...u1` must go **first**: `{ ...u1, active: false }`. Putting it last (`{ active: false, ...u1 }`) causes `u1.active` to overwrite `false`!
   - **Rust:** `..u1` **must always go last**, and simply means *"fill in any fields not explicitly listed above"*.

3. **Same rule applies to Destructuring:**
   `let User { name, .. } = u1;` will **Move** `name` out of `u1`. To read without consuming `u1`, destructure through a reference: `let User { name, .. } = &u1;` (making `name` have type `&String`). Also, Rust has no `...rest` syntax to bundle remaining fields into a new struct.

---

## 5. Discriminated Unions and enum with match

### Like JS/TS
If you liked **Discriminated Unions** in TypeScript, Rust's `enum` is the ultimate upgraded version:

```ts
// TypeScript
type Shape =
  | { kind: "circle"; radius: number }
  | { kind: "rect"; w: number; h: number };
```

```rust
// Rust
enum Shape {
    Circle { radius: f64 },
    Rect { w: f64, h: f64 },
}
```

Both enforce exhaustiveness checking — forgetting to handle a variant fails at compile time.

### BUT...

1. **Built-in discriminant tag, not simulated via a string field:**
   In TS you have to invent a `kind: "circle"` field and someone can still force an `as any` cast at runtime. In Rust, `enum` is a true language-level Sum Type built directly into memory, and you can even write `impl Shape { ... }` just like a `struct`.

2. **`match` blows `switch` out of the water:**
   - No *fall-through* (no `break;` needed).
   - Branches and destructures inner data in one go, supporting OR-patterns (`1 | 2`), ranges (`1..=5`), and match guards (`if x > 0`).
   - It is an **expression** that returns a value directly.

3. **Watch out for Move traps in `match`:**
   `match shape { ... }` will **Move** inner data out of `shape`! If you just want to inspect it and keep using `shape` afterward, write `match &shape` (or `match &mut shape` to mutate in place).

---

## 6. Absent Values: null, undefined, and Option

### Like JS/TS
Both provide safe ways to handle potentially absent values:
- TS uses `T | undefined`, optional chaining `?.`, and nullish coalescing `??`.
- Rust uses `Option<T>` (`Some(v)` or `None`), `.map()` / `.and_then()`, and `.unwrap_or()` / `.unwrap_or_else()`.

### BUT...

1. **No `null`, no `undefined`, and NO "truthy / falsy":**
   - **JS:** `if (count)` treats `0`, `""`, `NaN`, `null`, `undefined`, and `false` all as falsy → super prone to logic bugs when `0` or `""` are valid values!
   - **Rust:** `if` **only accepts `bool`**. `Option<i32>` and `i32` are **completely distinct types** → the compiler forces you to unwrap `Some`/`None` before touching the inner data. `Cannot read properties of undefined` never exists.

2. **Hidden performance trap between `??` (JS) and `.unwrap_or()` (Rust):**
   This is a trap JS devs step into all the time!
   - **JS:** `const port = envPort ?? getDefaultPort();` → `getDefaultPort()` **only runs if `envPort` is nullish** (short-circuit / lazy).
   - **Rust:**
     ```rust
     // WATCH OUT: get_default_port() ALWAYS RUNS FIRST, even if env_port is Some(3000)!
     let port = env_port.unwrap_or(get_default_port());

     // CORRECT (like JS ??): pass a closure (or function name) for lazy evaluation!
     let port = env_port.unwrap_or_else(|| get_default_port());
     let port = env_port.unwrap_or_else(get_default_port); // Even cleaner when no args are needed
     ```
   *Rule of thumb:* If the fallback is a cheap constant (`0`, `false`), use `.unwrap_or(0)`. If the fallback computes something or allocates a string like `String::from(...)`, **always use `.unwrap_or_else(...)`**.

---

## 7. Behavioral Contracts: interface, class vs trait, struct

### Like JS/TS
A `trait` in Rust acts as a behavioral contract very similar to a TypeScript `interface` (describing required methods and supporting generic constraints like `<T: MyTrait>`, akin to `<T extends MyInterface>`).

### BUT...

1. **Duck Typing (TS) vs. Nominal Explicit Implementation (Rust):**
   - **TS (Structural Typing):** As long as an object has matching field/method names and types for `interface Speaker`, TS considers it a `Speaker`.
   - **Rust:** Even if `struct Dog` already has `fn speak(&self)`, it **still does not implement `trait Speak`** until you write it explicitly:
     ```rust
     impl Speak for Dog {
         fn speak(&self) -> String {
             String::from("Woof!")
         }
     }
     ```
   *Huge upside of `trait`:* You can attach new methods (implement your own `trait`) onto built-in types like `i32`, `String`, or third-party structs (as long as you own either the `trait` or the type — the *Orphan Rule*). In JS/TS, monkey-patching `String.prototype` gets you slapped in code review!

2. **No `class` and no `extends` (Inheritance):**
   - Rust completely separates data (`struct` / `enum`) from behavior (`impl`). No prototype chains, no `super()`, no `Admin extends User`.
   - Instead, Rust uses **Composition + Traits**.

3. **No shape-shifting `this` and no `new` keyword:**
   - **JS:** `this` depends on *how the function is called* (`const f = obj.method; f()` loses `this`, forcing `.bind(obj)` or arrow functions).
   - **Rust:** The first parameter always explicitly declares `&self` (read), `&mut self` (mutate), or `self` (consume ownership). There is no `new` keyword; constructors are simply a naming convention `Self::new(...)` (an associated function, like a `static` factory).

4. **Static Dispatch (`impl Trait`) vs. Dynamic Dispatch (`dyn Trait`):**
   - **TS:** `interface` is erased at compile time; objects go through dynamic runtime property lookups.
   - **Rust:** By default, when you write `fn say(a: &impl Speak)` (or `<T: Speak>`), the compiler generates specialized machine code for each concrete type at compile time (*Static Dispatch / Monomorphization* — zero vtable overhead). Only when you need to mix multiple concrete types in the same collection (`Vec<Box<dyn Speak>>`) do you opt into *Dynamic Dispatch* with the `dyn` keyword.

---

## 8. Error Handling: try catch and Result

### Like JS/TS
Both allow lower-level functions to report errors and propagate error-handling responsibility upward to callers.

### BUT...

1. **Invisible errors in the dark (JS) vs. Errors exposed right in the function signature (Rust):**
   - **JS/TS:** Even in TypeScript, `function parseConfig(s: string): Config` **gives zero clue** about what errors it might `throw`! Forget a `try/catch` and the app crashes at runtime.
   - **Rust:** No `try / catch` and no `throw`. Recoverable errors are returned via `Result<T, E>` (where `T` is the success type and `E` is the error type). One glance at the signature reveals whether a function can fail, and the compiler **forces you to handle it** before extracting `T`.

2. **The `?` operator cleanly replaces re-throwing errors:**
   Instead of writing `try { ... } catch (e) { throw e; }`, Rust puts `?` at the end of a fallible expression:
   ```rust
   fn read_port(s: &str) -> Result<u16, std::num::ParseIntError> {
       let port = s.trim().parse::<u16>()?; // If Err -> early return Err right here!
       Ok(port)
   }
   ```

3. **`panic!` is NOT `throw`:**
   Do not use `panic!` (or indiscriminate `.unwrap()`) as a substitute for `throw` in normal business logic. `panic!` is reserved for **invariant violations / unrecoverable bugs** (like out-of-bounds indexing), not control flow to be caught like `try/catch`.

---

## 9. Ternary Operator, Question Mark, and Expression-Oriented Thinking

### Like JS/TS
Both aim for concise single-line conditional value assignment.

### BUT...

1. **No ternary operator `cond ? a : b`:**
   In Rust, **`?` is already reserved for error propagation (`Result`/`Option`)**! Instead of `? :`, Rust turns `if / else` itself (along with `match` and `{ ... }` blocks) into **value-returning expressions**:
   ```rust
   // JS: const label = score >= 5 ? "Pass" : "Fail";
   let label = if score >= 5 { "Pass" } else { "Fail" };
   ```
   *(Note: no `;` after `"Pass"` or `"Fail"`, but there is a `;` after the final `}` of the `let` statement).*

2. **A trailing `;` completely changes the meaning of the last line in `{ ... }`:**
   - **JS:** `{ return x + 1; }` — omit `return` and the function returns `undefined`.
   - **Rust:** The final line of a block/function **without `;`** is automatically the return value (like JS arrow implicit return `=> x + 1`). Accidentally add `;` at the end and the block evaluates to `()` (*unit type*, like `void`). When you want to exit early mid-function (`if ... { return ...; }`), **you must use the `return` keyword**.

---

## 10. Strings: string vs String, str

### Like JS/TS
Both use double quotes `"..."`, have convenient string interpolation (`format!("Hello {name}")` ↔ `` `Hello ${name}` ``), and offer familiar methods like `.trim()`, `.contains()`, `.starts_with()`, `.split()`.

### BUT...

1. **One `string` (JS) vs. Two types `String` and `&str` (Rust):**
   - **JS:** `string` is immutable and GC-managed. Slicing `.slice()` or concatenating allocates new strings automatically.
   - **Rust:**
     - `String`: owns a heap-allocated buffer; growable and mutable (`push_str`, `clear`).
     - `&str` (*string slice*): a read-only view (pointer + length) into existing string data, zero heap allocation. Functions taking read-only text should always accept `&str` (since it accepts both `"literal"` and `&my_string`).

2. **Indexing `s[0]` is forbidden:**
   - **JS:** `"Hello"[0]` yields `"H"`, but for emojis `"🦀"[0]` produces a broken UTF-16 half-surrogate (`'\ud83e'`).
   - **Rust:** Strings are always **UTF-8** encoded (characters take 1 to 4 bytes). Rust **forbids `s[0]` at compile time** so you never accidentally slice an accented character or emoji in half, and never mistake an $O(n)$ scan for $O(1)$ indexing. To iterate over characters, use `s.chars()`.

---

## 11. Modules and Package Management: npm and Cargo

### Like JS/TS
The ecosystem feels right at home if you've used `npm`/`pnpm`:
- [`Cargo.toml`](./Cargo.toml) ↔ `package.json`
- [`Cargo.lock`](./Cargo.lock) ↔ `package-lock.json` / `pnpm-lock.yaml`
- `crates.io` ↔ `npm` registry (`cargo add serde` ↔ `npm install serde`)
- `pub` ↔ `export` (in Rust everything is **private** by default; add `pub` to expose it)
- `use` ↔ `import`

### BUT...

1. **`import` pulls in files (JS) vs. `use` does NOT load files (Rust):**
   - **JS/TS:** Just write `import { foo } from "./bar";` and the bundler finds and loads `bar.ts`.
   - **Rust:** `use` only **creates a path shortcut** (*alias*); it never loads files! A new file like `src/bar.rs` only exists in the project once a parent file (`src/main.rs` or `src/lib.rs`) explicitly declares **`mod bar;`**.

2. **No per-project `node_modules` bloat & All-in-one Tooling:**
   - JS typically stitches together `npm/pnpm` + `tsc` + `eslint` + `prettier` + `vitest/jest` + `vite`.
   - Rust unifies everything under `cargo`: `cargo check` (fast check), `cargo clippy` (linter), `cargo fmt` (formatter), `cargo test` (test runner), `cargo build --release` (optimized build). Downloaded crates are cached globally per machine instead of duplicating hundreds of MBs of `node_modules` in every repo.

---

## 12. Asynchronous Programming: async await and Multithreading

*(You'll encounter this in the advanced stages — learn the mindset early so it won't catch you off guard)*

### Like JS/TS
Rust also uses `async fn` and `await` so asynchronous code reads sequentially and cleanly:
```rust
let data = fetch_user(id).await?;
```

### BUT...

1. **`.await` goes at the END:** JS writes `await fetchUser(id)`, while Rust writes `fetch_user(id).await` (allowing seamless chaining with `?`, e.g., `fetch_user(id).await?.name`).
2. **JS `Promise` is Eager vs. Rust `Future` is Lazy & Has No Built-in Runtime:**
   - **JS:** Calling `const p = fetch(url);` immediately kicks off execution in the background on Node.js/Browser's built-in Event Loop.
   - **Rust:** The standard library ships no Event Loop. Calling an `async fn` returns a `Future` that **sits completely idle** until you `.await` it or hand it to an external async runtime (most commonly `tokio`).
3. **True Multithreading without Data Races:**
   - JS defaults to a single-threaded Event Loop; utilizing multiple CPU cores requires spawning Workers and passing messages.
   - Rust runs **true OS multithreading** (`std::thread` or a multi-threaded executor), safely sharing memory directly thanks to the Borrow Checker + `Send`/`Sync` traits catching *Data Races* **at compile time**.

---

## 13. Quick Cheat Sheet: JS/TS to Rust

| JS / TS | Rust Equivalent | The "Sharp Turn" (Key Difference) |
| :--- | :--- | :--- |
| `const x = 1` | `let x = 1;` | Rust's `let` is **deeply** immutable (locks struct/`Vec` contents); `const` is **compile-time** |
| `let x = 1` | `let mut x = 1;` | Redeclaring `let x = ...` with the same name (Shadowing) is completely valid |
| `(x) => x + 1` | `\|x\| x + 1` | Callback params distinguish `fn` vs `Fn` / `FnMut` / `FnOnce`; use `move` when returning closures |
| `arr.map(f).filter(g)` | `v.iter().map(f).filter(g).collect()` | Rust is **Lazy** (runs only at `.collect()`/consumer); pick `.iter()`, `.iter_mut()`, or `.into_iter()` |
| `{ ...obj, a: 1 }` | `Obj { a: 1, ..obj }` | `..obj` always goes **last** and **Moves** non-`Copy` fields (partially consuming old `obj`) |
| `type U = { tag: ... }` | `enum U { ... }` | Native sum type, exhaustive `match` required; `match &u` to avoid Moving |
| `x ?? fallback()` | `x.unwrap_or_else(\|\| fallback())` | `.unwrap_or(fallback())` is **eager** (always evaluates `fallback()` even when `Some`!) |
| `x?.y` | `.map(\|v\| v.y)` or `?` | No `null`/`undefined`, no truthy/falsy; `if` only takes `bool` |
| `cond ? a : b` | `if cond { a } else { b }` | `?` is reserved for errors; omit `;` on the last line of `{ ... }` to return a value |
| `interface` + `class` | `trait` + `struct` / `impl` | No `extends`, no duck typing (must `impl Trait for Type`), no implicit `this` |
| `try / catch` + `throw` | `Result<T, E>` + `?` | Errors live right in the return type; `panic!` is not a catchable `throw` |
| `string` | `String` (Heap) & `&str` (slice) | UTF-8 strings; `s[0]` is forbidden, use `s.chars()` |
| `import` + `package.json` | `mod` + `use` + [`Cargo.toml`](./Cargo.toml) | `use` doesn't load files; parent file must declare `mod file_name;` |
| `await fn()` (Promise) | `fn().await` (Future) | Futures are **Lazy** and require an external runtime (like `tokio`) to execute |
