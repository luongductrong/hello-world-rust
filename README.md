# Interactive Rust Learning Roadmap

> **Language:** English | [Tiếng Việt](./README.vi.md)

> **Method:** Learn through **discussion + immediately writing and running code**, connecting every concept to real-world scenarios and compiler error messages. No reading textbooks cover-to-cover.  
> **Comparison Background:** **JavaScript/TypeScript** (strong), **Java** (fair), **C** (basic).  
> **Companion & Guide (AI Mentor):** Antigravity (Gemini 3.8 Flash - Google DeepMind)

Reference handbooks:

- [**Rust vs. JavaScript/TypeScript Comparison**](./rust-vs-js-ts.md)
- [**Data Types & Integer Overflow Guide**](./data-types.md)
- [**Comprehensive Operators & Expressions Guide**](./operators.md)
- [**Comprehensive Knowledge Notes**](./note.md)

## Stage 0: Cargo Toolchain & Environment _(Completed)_

- [x] Resolve Windows `os error 4551` (enable Developer Mode) to run `cargo run`
- [x] Understand Cargo project structure ([`Cargo.toml`](./Cargo.toml), [`Cargo.lock`](./Cargo.lock), [`src/main.rs`](./src/main.rs), [`.gitignore`](./.gitignore))
- [x] Master the daily command workflow: `cargo check`, `cargo run`, `cargo fmt`, `cargo clippy` _(`cargo test` will be practiced thoroughly in Stage 4)_
- [x] Install `rust-analyzer` in VS Code _(used throughout all exercises)_

## Stage 1: Core Syntax & Expression-Oriented Thinking _(Completed)_

- [x] Immutable variables by default (`let` vs `let mut`, `const`) _(applying shadowing when reading & parsing input)_
- [x] Basic data types & integer overflow (see details in [`data-types.md`](./data-types.md))
- [x] Operators, arithmetic & comparisons (see details in [`operators.md`](./operators.md))
- [x] Functions: statements vs expressions (trailing `;` in functions and `{ }` blocks)
- [x] Control flow: `if` returning values, `loop`, `while`, `for` with range `1..=10` _(applying `break value;` in mini-exercises)_
- [x] **Stage 1 Capstone Exercise:** CLI Number Guessing Mini-Game (combining `const`, `u32`, `shadowing`, `tuple`, value-returning `loop`, `std::io`, `parse`) ([`src/guessing_game.rs`](./src/guessing_game.rs))

## Stage 2: The Heart of Rust — Ownership, Borrowing & Slices _(Completed)_

- [x] Stack vs Heap via the `String` and `&str` pair
- [x] Move semantics: why can't you reuse a variable after passing it to a function?
- [x] References & Borrowing: `&T` (shared) vs `&mut T` (exclusive)
- [x] Understand and "befriend" Borrow Checker error messages
- [x] Slices (`&str`, `&[i32]`) _(practiced `&str` with `first_word`; `&[T]` will be applied with `Vec<T>` in Stage 4)_

## Stage 3: Safe Data & State — Struct, Enum, Option/Result _(Completed)_

- [x] `struct` + `impl` (methods `&self`, `&mut self`, `self`, and `Self::new`)
- [x] `enum` carrying associated data
- [x] Pattern matching: `match`, `if let`, `let ... else`
- [x] `Option<T>` (how Rust replaces `null`)
- [x] `Result<T, E>` (how Rust replaces `try / catch` & Exceptions)
- [x] **Stage 3 Integration Exercise:** Mini Vending Machine ([`src/vending_machine.rs`](./src/vending_machine.rs))

## Stage 4: Collections, Error Handling & Code Organization _(Completed)_

- [x] Lesson 4.1: `Vec<T>`, `HashMap<K, V>` & Entry API ([`src/lesson_4_collections.rs`](./src/lesson_4_collections.rs))
- [x] Lesson 4.2: Closures & Iterators (`.iter()`, `.into_iter()`, `.iter_mut()`, `.map()`, `.filter()`, `.collect()`, `.find()`) ([`src/lesson_4_iterators.rs`](./src/lesson_4_iterators.rs))
- [x] Lesson 4.3: Advanced Error Handling & the `?` Operator (instead of `.unwrap()`) ([`src/lesson_4_errors.rs`](./src/lesson_4_errors.rs))
- [x] Lesson 4.4: Module organization (`mod`, `pub`, `use`) & Unit Testing with `#[cfg(test)]`, `cargo test` ([`src/lesson_4_errors.rs`](./src/lesson_4_errors.rs))

## Stage 5: Traits, Generics & Capstone Mini-Project _(Completed - COURSE GRADUATED!)_

- [x] Lesson 5.1: Basic Traits & Derive (`Display`, `Debug`, `Clone`, `PartialEq`, Default methods) ([`src/lesson_5_traits.rs`](./src/lesson_5_traits.rs))
- [x] Lesson 5.2: Generics `<T>` & Trait Bounds (`impl Trait`, `where` clause, `T: Display + Clone`) ([`src/lesson_5_generics.rs`](./src/lesson_5_generics.rs))
- [x] Lesson 5.3: Static Dispatch (`impl Trait`) vs Dynamic Dispatch (`Box<dyn Trait>`) ([`src/lesson_5_dispatch.rs`](./src/lesson_5_dispatch.rs))
- [x] Lesson 5.4: **Stage 5 Capstone Mini-Project:** CLI Todo List Manager App (JSON file persistence with `serde`, CLI args parsing) ([`src/todo_list_cli.rs`](./src/todo_list_cli.rs))

---

# Advanced Roadmap: Advanced Rust for Tauri & Modern Backend (Continued)

> **Goal:** Master Concurrency, Async Runtime, Memory Management & Multi-threaded Shared State, preparing architecture-ready skills for Desktop apps (Tauri) and Web Services (Axum/Actix).

Advanced reference documentation:

- [**Advanced Knowledge Notes**](./note-advanced.md)

## Stage 6: Depth of the Type System — Lifetimes & Advanced Traits

- [x] Lesson 6.1: Lifetime syntax (`'a`), linked borrowing across references, Structs holding references (`struct View<'a>`), Anonymous Lifetime (`'_` in `tauri::State<'_, AppState>`) ([`src/lesson_6_lifetimes.rs`](./src/lesson_6_lifetimes.rs))
- [x] Lesson 6.2: Static `'static` lifetime (`&'static str`) vs Trait Bound `T: 'static` (prerequisite for data crossing thread boundaries) ([`src/lesson_6_lifetimes.rs`](./src/lesson_6_lifetimes.rs))
- [x] Lesson 6.3: Associated Types (`type Item;`, `type Error;` vs Generics `<T>`) & Thread-safe Trait Object Bounds (`dyn Trait + Send + Sync`) ([`src/lesson_6_associated_types.rs`](./src/lesson_6_associated_types.rs))

## Stage 7: Concurrency & Shared State — Fearless Concurrency

- [x] Lesson 7.1: Spawning OS Threads with `std::thread::spawn` + `move ||`, Marker Traits `Send` & `Sync` (how Rust guarantees thread safety at compile-time, why `Rc` is blocked across threads) ([`src/lesson_7_threads.rs`](./src/lesson_7_threads.rs))
- [x] Lesson 7.2: Interior Mutability: Differences between `RefCell` (single-thread) and `Mutex`/`RwLock` (multi-thread) ([`src/lesson_7_interior_mutability.rs`](./src/lesson_7_interior_mutability.rs))
- [x] Lesson 7.3: Idiomatic Patterns: `Arc<T>`, `Arc<Mutex<T>>`, and `Arc<RwLock<T>>` (sharing ownership & updating shared state across multiple reader/writer threads) ([`src/lesson_7_shared_state.rs`](./src/lesson_7_shared_state.rs))

## Stage 8: Industrial-Grade Error Handling (`thiserror` & `anyhow`)

- [x] Lesson 8.1: `thiserror` for Domain/Library logic — `#[derive(Error)]` macro, `#[error("...")]`, automating `Display` and `std::error::Error` with zero boilerplate ([`src/lesson_8_thiserror.rs`](./src/lesson_8_thiserror.rs))
- [x] Lesson 8.2: `anyhow` for Application / API Handler layer — flexibly aggregating all error types with `anyhow::Result<T>`, adding context with `.context()`, and failing fast with `bail!` ([`src/lesson_8_anyhow.rs`](./src/lesson_8_anyhow.rs))

## Stage 9: Asynchronous Programming with Tokio Runtime

- [x] Lesson 9.1: Async Rust Mindset: `async fn`, `.await`, Pull-based/Lazy nature of the `Future` trait (contrasted sharply with JavaScript's Eager Promise) ([`src/lesson_9_async_basics.rs`](./src/lesson_9_async_basics.rs))
- [x] Lesson 9.2: Tokio Runtime & `#[tokio::main]` macro, spawning async tasks with `tokio::spawn` (green threads) vs OS threads ([`src/lesson_9_tasks.rs`](./src/lesson_9_tasks.rs))
- [x] Lesson 9.3: Managing locks and heavy work in Async: `tokio::sync::Mutex` vs `std::sync::Mutex` (deadlock pitfalls when holding locks across `.await`), offloading blocking I/O with `tokio::task::spawn_blocking` ([`src/lesson_9_locks_and_blocking.rs`](./src/lesson_9_locks_and_blocking.rs))

## Stage 10: Advanced Capstone Project — Multi-threaded State Management System (Tauri / Backend Architecture) _(Completed - ADVANCED TRACK GRADUATED!)_

- [x] Lesson 10.1: Building a State Manager & Background Task Runner: Integrating `Arc<RwLock<AppState>>`, running asynchronous background workers with Tokio, comprehensive error handling with `thiserror` & `anyhow` (standard pattern for Backend APIs / Tauri App State) ([`src/capstone.rs`](./src/capstone.rs))

---

_Assisted-by: **Antigravity** (Gemini 3.8 Flash)_
