### Lesson 0: Mastering Cargo & the Daily Rust Coding Workflow

> **Language:** English | [Tiếng Việt](./note.vi.md)

1. **`cargo check`** — _Fastest code check (run continuously while coding)_
2. **`cargo run`** (and `cargo build`) — _Compile and run_
   - `cargo build`: compiles code into an executable `target\debug\hello-world.exe` (dev mode, fast compilation for debugging). When you need a speed-optimized release binary, use `cargo build --release` (placed in `target\release\`).
   - `cargo run`: automatically builds if code changed, then immediately runs that `.exe` file.

3. **`cargo fmt`** — _Automatically format code to Rust standards_
   - `cargo fmt`: automatically fixes indentation, whitespace, and sorts `use` imports directly in files.
   - `cargo fmt --check`: only checks if files conform to formatting standards (without modifying them).

4. **`cargo clippy`** — _Assistant for catching "code smells" & suggesting idiomatic Rust_

5. **`cargo test`** & **`cargo add`** _(used in later stages)_
   - `cargo test`: runs automated tests in the project.
   - `cargo add <crate_name>`: adds external libraries to [`Cargo.toml`](./Cargo.toml) (no need to open and edit manually).

**Standard workflow rhythm in VS Code:**
Write code (watch hints/red squiggles from `rust-analyzer`) → Save (`Ctrl + S` auto-runs `fmt`) → `cargo clippy` / `cargo check` → `cargo run` to verify results.

---

### Lesson 1: Variables, Data Types & Functions (Compared with TS / Java / C)

#### 1. Variables: `let`, `let mut`, `const`, and Shadowing

- **`let` is immutable by default:** like `const` in JS/TS or `final` local variables in Java. To mutate a value, you must declare **`let mut`**.
- **`const` in Rust:** a _compile-time_ constant (like `static final` constants in Java); **must** specify its type explicitly and use UPPERCASE (`const MAX_RETRY: u32 = 3;`).
- **Shadowing:** redeclaring `let x = ...` with the same name in the same scope is valid, and can even **change its data type** (e.g., `let input = "42"; let input: i32 = 42;`), unlike JS/TS/Java which report a duplicate variable error.

#### 2. Basic Data Types (Scalar & Compound)

- **Integers:** `i8..i128` (signed), `u8..u128` (unsigned). Default is `i32`. `usize` / `isize` match the system pointer size (32/64-bit, used for array indexing like `size_t` in C).
- **Floats:** `f64` (default, like JS `number` / Java `double`) and `f32`.
- **Others:** `bool` (`true`/`false`), `char` (4-byte Unicode, uses single quotes `'🦀'`), strings use double quotes.
- **Tuple:** `(i32, f64, bool)` — like a TS tuple, accessed via `tup.0` or destructuring `let (a, b, c) = tup;`.
- **Array:** `[i32; 3]` — **compile-time fixed length** (like static arrays in C). Growable arrays like JS `Array` / Java `ArrayList` are `Vec<T>` (covered later).

#### 3. Functions & Expression-Oriented Thinking

- Parameters and return values **must** have explicit types: `fn add(a: i32, b: i32) -> i32`.
- **Statement vs Expression:**
  - A line ending with `;` is a _statement_ (performs an action, returns no value).
  - The final line inside `{ ... }` **without `;`** is an _expression_ — automatically serving as the return value (like `=> a + b` arrow functions in JS). Adding `;` at the end makes the function return `()` (_unit type_, equivalent to `void`).
- **Block `{ ... }`:** Is an _expression_ that creates a local scope and evaluates to its trailing line without `;` (not an anonymous function/closure; real closures in Rust use `|x| x + 1`, equivalent to `(x) => x + 1` in JS).
- **Float precision & formatting note:** `f64` uses IEEE 754 so it has binary rounding inaccuracies like JS (e.g., `37.0 * 1.8 + 32.0 = 98.60000000000001`). When printing, use `println!("{fahrenheit:.1}");` to display 1 decimal place.

#### 4. Control Flow (`if/else`, `loop`, `while`, `for`)

- **No ternary operator `? :`** — use `if/else` directly as an expression: `let status = if temp > 37.5 { "Fever" } else { "Normal" };`.
- The condition after `if` / `while` **must be a `bool`** (no truthy/falsy like JS or `0`/`1` like C), and **does not need parentheses** `(...)`.
- **3 loop constructs:**
  - `loop { ... }`: infinite loop (replaces `while (true)`), can `break value;` to return a value.
  - `while cond { ... }`: conditional loop.
  - `for i in 1..=5 { ... }`: range loop (`1..5` is 1→4, `1..=5` is 1→5) or element iteration. Rust **does not have** C-style `for (i = 0; i < n; i++)`.

- "Everything is an expression" mindset

  `let label = if x > 0 { "positive" } else { "non-positive" };`

#### 5. Splitting Files into Basic Modules (`mod` & `pub`)

- In [`src/main.rs`](./src/main.rs), declare `mod lesson_1;` to tell the compiler to load [`src/lesson_1.rs`](./src/lesson_1.rs) (unlike JS/TS where `import` pulls files automatically, Rust requires `mod` to load a file).
- Functions inside a module are **private** by default; to call them from outside, add `pub fn ...`. Call via `lesson_1::run();` or `use lesson_1::run;` then `run();`.

#### 6. Reading Keyboard Input (`std::io`) & Parsing Strings to Numbers (`parse`)

- Read 1 line from the terminal: create `let mut input = String::new();` then call `std::io::stdin().read_line(&mut input)` (`read_line` appends `\r\n` at the end, so you need `.trim()`).
- When using `print!("...")` without a newline, call `io::stdout().flush().unwrap();` to flush text to the screen before blocking for input.
- Safely parse string → number with `parse()` (returns `Result` instead of `NaN` like JS):
  ```rust
  let guess: u32 = match input.trim().parse() {
      Ok(num) => num,
      Err(_) => continue,
  };
  ```

---

### Lesson 2: Ownership, Borrowing & Slices ("The Heart of Rust")

#### 1. Why Ownership? (Compared to C & JS/Java)

- **C:** manual `malloc`/`free` → fast, but prone to _double free_ or _use-after-free_.
- **JS/Java:** Garbage Collector (GC) → safe, but consumes RAM / causes GC pauses, with many variables pointing to and mutating the same object.
- **Rust:** **no GC, no manual `free`** — the compiler tracks the Owner at compile time and inserts `drop()` automatically right when the Owner goes out of scope `}`.
- **3 Golden Rules:** (1) Every value has a single Owner; (2) There can only be 1 Owner at a time; (3) When the Owner leaves scope, the value is automatically dropped (`drop()`).

#### 2. `Copy` (Stack) vs `Move` (Heap) & `Clone`

- **`Copy` types** (fit cleanly on the Stack: `i32`, `f64`, `bool`, `char`, tuples of all `Copy` types): `let y = x;` copies the value, so both `x` and `y` remain completely usable.
- **Heap-owning types** (like `String`, `Vec<T>`):
  - `let s2 = s1;` does **NOT** create 2 shared references like JS/Java — it performs a **Move** (transfers ownership to `s2`, invalidating `s1` at compile time to prevent _double free_).
  - Passing a `String` (without `&`) into a function also **Moves** ownership into that function; when the function ends, the variable is dropped (`drop()`).
  - To truly duplicate Heap data (deep copy), call `.clone()` explicitly: `let s2 = s1.clone();`.

#### 3. References & Borrowing (`&T` vs `&mut T`)

- **Reference (`&`)** is a safe reference (never `null`, never points to already-dropped memory), allowing functions to **borrow** data without taking Ownership.
- **Borrow Checker Rules (preventing Data Races at compile time):**
  - **`&T` (Shared / Immutable Reference):** Read-only borrow — **multiple places** can hold `&T` simultaneously, with no mutation allowed.
  - **`&mut T` (Exclusive / Mutable Reference):** Mutable borrow — at any given time, there can be **at most ONE `&mut T`**, and nobody else can hold either `&T` or `&mut T` at the same time.
- **Non-Lexical Lifetimes (NLL):** A borrow ends right at **the last line where that reference variable is actually used** (no need to wait until the closing `}` of the block).
- When mutating a primitive via `&mut`, use the dereference operator `*` (e.g., `*n += 1;`); when calling methods (like `s.push_str("!")`), Rust automatically dereferences for you.

#### 4. Slices (`&str` and `&[T]`)

- A **Slice** is a reference to a **contiguous sequence** of data (just a pointer + length `len`, owning no Heap memory).
- **`&str` vs `&String`:**
  - `String`: owns a Heap-allocated string, growable (`push`, `push_str`, `clear`).
  - `&str`: read-only _string slice_. Always prefer `s: &str` for read-only string parameters because it accepts `&String` (via _Deref coercion_), string literals `"abc"`, and slices `&s[0..3]`.
  - Only use `&mut String` when the function needs to modify the original string's length/content, and return `String` when creating a new string.
- **Same for arrays/Vec:** use `&[T]` (e.g., `nums: &[i32]`) instead of `&Vec<i32>` so it accepts arrays `[i32; N]`, `Vec<i32>`, and slices `&arr[1..3]`.
- **UTF-8 Warning:** Slicing `&s[start..end]` slices by **bytes**; slicing in the middle of an accented character or emoji will panic! Use `char_indices()` or `.find(...)` to get safe byte offsets.
- **Trailing expression vs early `return`:** Only use an expression (no `return`, no `;`) on the final line returning from a block/function; when exiting early inside a `for` / `loop`, **you must use `return ...;`**.
- **Understanding the `clear()` + slice error:** `word` borrows `&sentence` until the final `println!("{word}")`; so when `sentence.clear()` intervenes and requests `&mut sentence`, the Borrow Checker flags an error **right on the `clear()` line** because that mutation request conflicts with the still-active read borrow.

---

### Lesson 3: Struct, Enum, Option/Result & Pattern Matching

#### 1. `struct` & `impl` (Separating Data from Behavior)

- Rust **has no `class` and no `extends` inheritance**: `struct` only declares data fields, while `impl StructName { ... }` holds functions/methods attached to that struct.
- **`#[derive(Debug)]`:** placed above a `struct` for quick debug printing with `{:?}` or `{:#?}` (pretty-print).
- **3 familiar shorthand forms:**
  - Field init shorthand: `Task { title, done: false }` (like `{ title }` in JS).
  - Struct update: `Task { done: true, ..task }` (like `{ ...task, done: true }` — **be careful:** non-`Copy` fields like `String` will be **Moved** to the new struct!).
  - Prefer `String` (over `&str`) inside `struct` definitions so the struct owns its data, avoiding complex lifetime annotations.
- **Functions & Methods in `impl`:**
  - **Associated function** (no `self`): like a `static` method/factory in Java, called with `::` (e.g., `Task::new(...)` returning `Self`).
  - **Method** (has `self` as its first parameter, called with `.`):
    - `&self`: read-only borrow (most common).
    - `&mut self`: mutable borrow (original variable must be `let mut`).
    - `self`: **Moves** ownership into the method (the old variable disappears after the call).
- **Partial Move in a `struct`:** Rust tracks Ownership down to **each individual field**. When using `..u1`, `Copy` fields (like `u8`) remain usable on `u1`, whereas non-`Copy` fields (like `String`) are Moved to `u2`, leaving `u1` _partially moved_ (neither `u1` as a whole nor the Moved field can be used again).
- **Other `struct` forms:** Tuple struct `struct Color(u8, u8, u8);` (gives a distinct type name to a tuple to avoid mix-ups) and Unit-like struct `struct Marker;` (0 bytes).

#### 2. `enum` Carrying Data & Pattern Matching (`match`, `if let`, `let ... else`)

- **`enum` in Rust ≈ TypeScript Discriminated Union** (built right in, no manual `type` tag field needed). An `enum` can mix all 3 variant kinds:
  - Unit variant: `Quit`
  - Tuple variant: `Write(String)`, `ChangeColor(u8, u8, u8)`
  - Struct variant: `Move { x: i32, y: i32 }`
- `enum` can also have `impl EnumName { ... }` with `&self`, `&mut self`, `self` just like `struct`.
- **`match` (a massive upgrade over `switch`):**
  - **No fall-through** (no `break` needed), **must cover 100% of variants** (Exhaustive — missing a branch is a compile error), and **is an expression** returning a value.
  - **Default branch:** use `other => ...` (binds the value) or `_ => ...` (ignores it without Moving the value). You can combine branches `1 | 2 => ...`, use ranges `1..=5 => ...`, or add `if` conditions (_match guards_).
  - **Ownership trap in `match`:** `match msg` Moves inner fields out; to read only, use `match &msg` (extracted bindings automatically become `&...` via _Match Ergonomics_); to mutate, use `match &mut msg`.
- **`if let`:** Used when you only care about a single pattern (replaces `match` with `_ => ()`). Syntax: `if let Pattern = value { ... }` (pattern on the left, value on the right).
- **`let ... else`:** Super concise early return — if it matches, the bound variables are available directly in the outer scope; otherwise, the `else` branch must diverge (`return` / `break` / `continue` / `panic!`).
- **Why does matching `&TaskStatus` yield `&String` (instead of `&str`)?** Because `Blocked(String)` holds a `String` inside, borrowing the enum (`&TaskStatus`) preserves the original inner type as `&String` (it only coerces to `&str` when passed into a function expecting `&str`).
- **Switching to another variant inside an `&mut self` method:** use `*self = Self::NewVariant { ... };` (dereference `self` to overwrite the entire enum value). Similarly, when modifying numeric fields inside a `match &mut self` arm, use `*field = ...;`.

#### 3. `Option<T>` — Completely Replacing `null` / `undefined`

- Rust **has no `null` or `undefined`**. Every potentially absent value is wrapped in `enum Option<T> { Some(T), None }` (in the prelude, so you write `Some(...)` and `None` directly).
- `Option<T>` and `T` are **two distinct types** → the compiler forces you to unwrap and check for `None` before using the value, eliminating `NullPointerException` / `Cannot read properties of undefined` forever.
- **Most common ways to handle `Option<T>`:**
  - `match opt { Some(v) => ..., None => ... }`: handle both branches.
  - `if let Some(v) = opt { ... }` or `let Some(v) = opt else { return; };`: handle only the present case or exit early.
  - `.unwrap_or(default)` / `.unwrap_or_else(|| ...)`: provide a fallback value if `None` (equivalent to `??` in JS/TS).
  - `.as_ref()`: converts `Option<String>` → `Option<&String>` to borrow read-only without Moving inner data.
  - `.unwrap()` / `.expect("msg")`: force-unwrap, **panics** on `None` (only use in tests/examples or when 100% certain it can never be `None`).

#### 4. `Result<T, E>` — Replacing `try / catch` & Exceptions

- Rust **has no `try / catch` and no `throw` exceptions**. Fallible operations return `enum Result<T, E> { Ok(T), Err(E) }` (`Ok` and `Err` are in the prelude).
- Just looking at the function signature (e.g., `Result<u8, String>` or `Result<(), String>`) tells you immediately that it can fail and what error info it carries; the compiler forces you to handle `Result`.
- **`Option` vs `Result`:** `Option<T>` is for when "nothing found" is normal; `Result<T, E>` is for when an operation fails and you need to know the **error reason `E`**.
- **Ways to handle `Result<T, E>`:**
  - `match`, `if let Ok(v) = ...`, `let Ok(v) = ... else { return Err(...); }`: same as `Option`.
  - `.unwrap_or(default)` / `.unwrap_or_else(|err| ...)`: fallback value (prefer `unwrap_or_else` to log `err`).
  - `.expect("reason")` / `.unwrap()`: panics on `Err` (prefer `expect` over `unwrap` for a clear crash message).
  - **The `?` operator:** Inside a function that also returns `Result` (or `Option`), placing `?` at the end of an expression (`let pct = parse_progress(s)?;`) unwraps `Ok(v)` or immediately returns `Err(e)` if it fails.
- **Converting back and forth:** `Option::ok_or(err)` turns `Option<T>` → `Result<T, E>`; `Result::ok()` turns `Result<T, E>` → `Option<T>` (discarding error details).
- **Disjoint Field Borrowing:** Calling an intermediate method `self.find_drink(id)` returning `&mut DrinkSlot` locks the **entire `self`** due to the method signature. Borrowing the field directly inline (`self.slots.iter_mut().find(...)`) lets Rust see you only locked `self.slots`, allowing you to freely read/mutate independent fields like `self.balance` or `self.revenue`.

---

### Lesson 4: Collections, Iterators, Tests & Error Handling

#### 1. `Vec<T>` (Dynamic Heap Array)

- Creation: `Vec::new()`, `Vec::with_capacity(n)`, or `vec![1, 2, 3]`.
- Operations: `.push(x)`, `.pop() -> Option<T>`, `.remove(idx) -> T`, `.len()`, `.is_empty()`. Read-only functions should accept slice `&[T]`.
- **Reading elements:** `&v[i]` **panics** if out of bounds; `v.get(i)` returns **`Option<&T>`** (100% safe).
- **2 Ownership traps:**
  - You cannot Move a non-`Copy` element (like `String`) out via `let s = v[0];` (borrow `&v[0]` or extract via `.remove(0)` / `.pop()`).
  - You cannot hold `&v[0]` and call `v.push(...)` at the same time (because `push` may reallocate the Heap buffer, leaving the old reference dangling).
- **3 `for` iteration modes:** `&v` (`&T`), `&mut v` (`&mut T`, mutate via `*x = ...`), `v` (Moves the entire `v`).

#### 2. `HashMap<K, V>` (`use std::collections::HashMap;`)

- `insert(k, v)` **Moves** `k` and `v` if they are not `Copy`. Read via `.get(&k) -> Option<&V>` (for `String` keys, you can pass `&str` directly). For `Copy` values, you can write `.get(k).copied().unwrap_or(0)`.
- **Order is not guaranteed** when iterating with `for (k, v) in &map`.
- **Entry API (single hash lookup):**
  - `map.entry(key).or_insert(default)` returns `&mut V` — inserts `default` if the key is missing, then lets you mutate directly via `*count += 1;`.
  - You can chain `.and_modify(|val| ...).or_insert(init)` to update an existing key or insert an initial value when missing.
- **Using custom types as `HashMap` keys:** Key types must derive `#[derive(Hash, PartialEq, Eq)]`. Adding `Clone, Copy` (e.g., for simple enums) lets you pass `key` straight into `.entry(key)` without Moving the original variable.
- **Mental Model to avoid confusion across Collection methods:**
  - Names with `get`, `as_...`: **borrow only** (`&T` or `Option<&T>`), original data stays intact.
  - Names with `remove`, `pop`, `into_...`: **take ownership / Move** (`T` or `Option<T>`), extracting elements out of the collection.
  - Square brackets `v[i]`: can **panic**; `.get()`, `.pop()`: **safe** (return `Option`).
  - `.copied()`: turns `Option<&T>` → `Option<T>` (for `Copy` types like numbers, drops the reference cleanly); `.cloned()`: turns `Option<&T>` → `Option<T>` (clones Heap data when `T` is `String`).

#### 3. Closures & Iterators (Functional Mindset & Zero-Cost Abstraction)

- **Closure:** Anonymous function, syntax `|x| x * 2` (equivalent to `(x) => x * 2` in JS). Multiple params: `|a, b| a + b`. Multi-line: `|x| { let y = x + 1; y * 2 }`.
- **Iterators in Rust are "Lazy":** Calling `.map()`, `.filter()` only constructs a processing pipeline and **does not execute immediately**, avoiding intermediate array allocations in RAM like JS. Only when calling a _consuming adapter_ (`.collect()`, `.sum()`, `.count()`, `.find()`) is data pulled through the pipeline.
- **The 3 Iterators by Ownership:**
  - `v.iter()` $\to$ read-only borrow `&T` (original collection preserved).
  - `v.iter_mut()` $\to$ mutable borrow `&mut T` (mutates each item in place via `*item = ...`).
  - `v.into_iter()` $\to$ takes ownership `T` (Move — original `v` is consumed and unavailable afterward).
- **Why does `.filter()` have `&&`?** Because `filter` only borrows to test the predicate rather than consuming elements, its closure always receives an extra reference layer `&Item`. Once filtered, `filter` yields the original `Item` unchanged (e.g., `&Order` stays `&Order` when passed to `map`).
- **Common adapters:**
  - `.map(|x| ...)`: transforms each element.
  - `.filter(|item| ...)`: filters by predicate (receives `&item`, returns `bool`).
  - `.find(|item| ...)`: finds the first matching item, returning `Option<&T>` (short-circuits immediately).
  - `.sum()`: computes sum (requires an addable type).
  - `.any(|item| ...)` / `.all(|item| ...)`: checks if at least one / all elements match (returns `bool`).
  - `.flat_map(|x| ...)`: maps and flattens nested collections in one pass.
- **`.collect()` & Turbofish `::<...>`:**
  - Collect into `Vec<&str>` with zero clones: `.map(|item| item.name.as_str()).collect::<Vec<&str>>()`.
- **`HashMap` ordering:** Rust uses SipHash with an independent random seed (`RandomState`) per instance to prevent HashDoS attacks. Thus two `HashMap`s with identical items may print in different orders; use `indexmap` to preserve insertion order, or `BTreeMap` for sorted keys.

#### 4. Idiomatic Error Handling: Custom Error Enum & `?` Operator

- **Don't overuse `Result<T, String>` or `.unwrap()`:** Plain `String` errors cannot be safely matched with `match`. Define an `enum` containing specific error variants (with structured context data).
- **The `?` (Try) Operator:**
  - Placed after an expression returning `Result`: if `Ok(v)`, extracts `v`; if `Err(e)`, automatically executes **`return Err(e.into());`** to exit the parent function early.
  - Same for `Option`: `let v = opt?;` executes `return None;` if `None`.
  - Requirement: The enclosing function must return a compatible `Result` (or `Option`).
- **"Pocket" error conversion methods:**
  - `Option` $\to$ `Result`: `.ok_or(err)` or `.ok_or_else(|| err)` (closure saves RAM when constructing errors lazily).
  - Map error type: `.map_err(|e| MyError::From(e))?`.
  - `Result` $\to$ `Option`: `.ok()` (turns `Ok(v)` $\to$ `Some(v)`, `Err` $\to$ `None`).
- **No `?` needed on the final expression:** If the last call already returns the exact `Result` type required by the parent function, omit `?` and omit `;` to return it directly.

#### 5. Module Organization (`mod`, `pub`, `use`) & Unit Tests (`cargo test`)

- **Module mindset:** The filesystem in Rust does not auto-import like JS. Every file must be registered via `mod file_name;` from `main.rs` (or a parent module).
- **Visibility:** Everything is **private** by default. Add `pub` to expose publicly; `pub(crate)` for project-internal visibility.
- **Built-in Unit Testing (Zero-dependency):**
  - No need to install external test frameworks like Jest/Vitest. Just run `cargo test`.
  - Tests live right at the bottom of source files in a block:

    ```rust
    #[cfg(test)]
    mod tests {
        use super::*; // Imports all parent functions/structs (even private ones!)

        #[test]
        fn test_arithmetic() {
            assert_eq!(2 + 2, 4);
        }
    }
    ```

  - `#[cfg(test)]`: Only compiled during `cargo test`; release builds (`cargo build --release`) strip it out completely with zero bytes of overhead.
  - Assertion macros: `assert!(cond)`, `assert_eq!(left, right)`, `assert_ne!(left, right)`.
  - Test functions can return `Result<(), E>` so you can use `?` smoothly inside tests.

---

### Lesson 5: Traits, Generics & Polymorphism

#### 1. Traits & `impl Trait for Type` Syntax (Compared to TS Interface & Java)

- **What is a Trait?** Defines a "behavioral contract". Similar to `interface` in TS/Java, but completely decoupled from `struct` data definitions.
- **Syntax:**

  ```rust
  trait Summary {
      fn summarize(&self) -> String;
      // Default method (structs aren't forced to override):
      fn preview(&self) -> String {
          format!("Preview: {}", self.summarize())
      }
  }

  impl Summary for Article {
      fn summarize(&self) -> String { ... }
  }
  ```

- **Orphan Rule:** You can only `impl Trait for Type` when at least either `Trait` or `Type` belongs to your own crate (preventing conflicts / monkey-patching). However, you are totally free to `impl MyTrait for String` or `impl MyTrait for i32`!
- **`#[derive(...)]`:** Automatically generates implementations for common standard traits (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`).
- **`Display` vs `Debug`:**
  - `Debug` (`{:?}`): For developers inspecting internals; use `#[derive(Debug)]`.
  - `Display` (`{}`): For end-user output. **Cannot be derived** — you must write `impl std::fmt::Display for MyType`. Implementing `Display` automatically gives your struct `.to_string()`.
- **`From` and `Into`:** Safe type conversion traits. Implementing `impl From<A> for B` causes Rust to automatically provide `Into<B> for A`. (The `?` operator uses `From`/`Into` to convert error types implicitly).

#### 2. Generics `<T>` & Trait Bounds (Capability Constraints)

- **Monomorphization:** Rust compiles Generics into specialized machine code for each concrete type at compile time $\to$ **Zero-cost abstraction**, running as fast as C without Java's _Type Erasure_ or boxing overhead.
- **Trait Bounds:** Because the compiler won't allow arbitrary operations on `<T>`, you constrain `T` with the required capabilities (traits):
  - `impl Trait` syntax: `fn show(item: &impl Display)` (concise, intuitive).
  - `<T: Trait>` syntax: `fn cmp<T: PartialEq>(a: &T, b: &T)` (enforces that `a` and `b` are the exact same type).
  - `where` clause: When combining multiple traits (`+`) or multiple generic params, move bounds to the bottom for clean readability:
    ```rust
    fn process<T, U>(t: &T, u: &U)
    where
        T: Display + Clone,
        U: Debug + PartialEq,
    { ... }
    ```
- **Generic Struct & Conditional Methods:** You can define `struct Container<T> { value: T }` and `impl<T: Display> Container<T>` to grant extra methods only to types `T` that satisfy the bound.
- **Closure Traits (`Fn`, `FnMut`, `FnOnce`):**
  - In Rust, functions taking closures must use generics with trait bounds:
    - `Fn(&T) -> U`: Closure only borrows read-only `&`, safe to call repeatedly (used in `filter`, `find`).
    - `FnMut(&mut T) -> U`: Closure can mutably borrow `&mut` captured environment variables, callable multiple times.
    - `FnOnce(T) -> U`: Closure Moves captured variables into its body, callable **at most once**.

#### 3. Static Dispatch (`impl Trait`) vs Dynamic Dispatch (`Box<dyn Trait>`)

- **The Size Requirement (`Sized`):** Rust requires every element in a `Vec<T>` to have the same compile-time known byte size. Different structs (`Email`, `Sms`) implementing `Notification` can have different sizes, so they cannot be put directly into `Vec<Notification>`.
- **Static Dispatch (`impl Trait` or `<T: Trait>`):**
  - The compiler duplicates/specializes code at compile time (Monomorphization).
  - Maximum speed (zero overhead, inlining), but each call site works with **a single concrete type**.
- **Dynamic Dispatch (`dyn Trait` & `Box<dyn Trait>`):**
  - For collections holding **multiple different concrete types** implementing the same Trait (Heterogeneous collections).
  - Because size is unknown at compile time (_Dynamically Sized Type_ - DST), it must sit behind a pointer: `&dyn Trait` or `Box<dyn Trait>`.
  - Uses a _Fat pointer_: one pointer to the Heap data + one pointer to the virtual method table (_vtable_) for runtime lookup.
  - Analogous to `interface` in Java/TypeScript or `virtual` functions in C++.

#### 4. External Crates: Serde, File I/O & CLI Args (Industry-Standard Ecosystem)

- **Installing external crates:** `cargo add serde --features derive` and `cargo add serde_json`.
- **Serde (Serialize / Deserialize):** Annotate structs/enums with `#[derive(Serialize, Deserialize)]`.
  - Object $\to$ JSON String: `serde_json::to_string_pretty(&data) -> Result<String, Error>`
  - JSON String $\to$ Object: `serde_json::from_str::<T>(&content) -> Result<T, Error>`
- **Disk File Read / Write (`std::fs`):**
  - Read string from file: `std::fs::read_to_string(path) -> Result<String, std::io::Error>`
  - Write string to file: `std::fs::write(path, content) -> Result<(), std::io::Error>`
  - Check if file exists: `std::path::Path::new(path).exists()`
- **Reading Command-Line Arguments:**
  - `let args: Vec<String> = std::env::args().collect();`
  - `args[0]` is the executable path, `args[1]` is the subcommand (`add`, `list`, `done`...), `args[2]..` are the accompanying arguments.
  - Functions accepting an args list should take `args: &[String]` (zero-allocation slice borrow) rather than forcing conversion to `Vec<&str>`.
- **Distinguishing `let mut x: &T` vs `let x: &mut T`:**
  - `let task = items.iter_mut().find(...)` returns `Option<&mut Task>`. Here `task` holds a _mutable reference_ (`&mut Task`). Since the reference variable `task` itself does not need to be reassigned to a different address, you do NOT need `let mut task`, yet mutating the inner data via `task.done = true;` is completely valid!
- **`Option` and `Result` also have `.map()`:** Just like `Vec`, `opt.map(|s| s.as_str())` converts `Option<String>` to `Option<&str>` cleanly without a verbose `match`.

---

**Continue to the advanced track:** See [**Advanced Knowledge Notes (note-advanced.md)**](./note-advanced.md)
