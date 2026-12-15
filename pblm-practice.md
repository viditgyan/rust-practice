# Beginner Rust Practice Roadmap

A progressive list of coding problems designed to help you master Rust's syntax, memory model, and standard library.

---

## Phase 1: Syntax, Control Flow & User Input

### 1. Temperature Converter
* **Goal:** Ask the user for a temperature and a unit (`C` or `F`), then convert and print the result.
* **Concepts:** Immutable vs. mutable (`mut`) variables, floating-point types (`f64`), basic arithmetic, and `println!` formatting.

### 2. Nth Fibonacci Number
* **Goal:** Take an integer `n` and compute the `n`th Fibonacci number iteratively.
* **Concepts:** `loop`, `while`, and `for` loops, integer overflow awareness (`u64` / `u128`), and functions with return values.

### 3. Number Guessing Game
* **Goal:** Pick a secret number between 1 and 100, loop until the user guesses it, and print whether each guess is too high or too low.
* **Concepts:** Reading terminal input (`std::io::stdin`), string trimming and parsing (`.trim().parse()`), and `match` expressions.

### 4. FizzBuzz with Pattern Matching
* **Goal:** Print numbers from 1 to 100. For multiples of 3 print `"Fizz"`, for 5 print `"Buzz"`, and for both print `"FizzBuzz"`.
* **Concepts:** Tuple matching (`match (i % 3, i % 5)`), ranges (`1..=100`), and modulo arithmetic.

---

## Phase 2: Ownership, Borrowing & Strings

### 5. First Word Extractor
* **Goal:** Write a function `first_word(s: &str) -> &str` that returns the first word of a sentence (up to the first space) without allocating new memory.
* **Concepts:** String slices (`&str`), borrowing rules, `.as_bytes()`, and `.iter().enumerate()`.

### 6. Pig Latin Converter
* **Goal:** Convert words into Pig Latin (`"first"` -> `"irst-fay"`, `"apple"` -> `"apple-hay"`).
* **Concepts:** `String` vs. `&str`, UTF-8 character iteration (`.chars()`), `format!`, and string mutation (`push_str`).

### 7. In-Place Vector Filter
* **Goal:** Write a function `remove_negatives(nums: &mut Vec<i32>)` that removes all negative numbers from a vector without creating a new vector.
* **Concepts:** Mutable references (`&mut`), borrow checker constraints, and `Vec::retain`.

### 8. Word & Character Counter
* **Goal:** Take a multi-line string and return the count of lines, words, and Unicode characters.
* **Concepts:** Iterators (`.lines()`, `.split_whitespace()`, `.chars().count()`), and returning tuples `(usize, usize, usize)`.

---

## Phase 3: Structs, Enums & Error Handling

### 9. Rectangle Geometry Calculator
* **Goal:** Create a `Rectangle` struct with `width` and `height`. Implement methods for `area(&self)`, `perimeter(&self)`, `can_hold(&self, other: &Rectangle)`, and an associated constructor `Rectangle::square(size: u32)`.
* **Concepts:** `struct`, `impl` blocks, `&self` vs. associated functions, and `#[derive(Debug)]`.

### 10. Vending Machine State Machine
* **Goal:** Model a vending machine using enums for `State` (`Idle`, `HasCoin`, `Dispensing`) and `Event` (`InsertCoin`, `SelectItem`, `Cancel`), writing a transition function `next_state(state: State, event: Event) -> State`.
* **Concepts:** Enums with data variants, exhaustive `match` arms, and moving ownership across states.

### 11. Safe Calculator (No Panics)
* **Goal:** Build a calculator function `calculate(op: char, a: f64, b: f64) -> Result<f64, String>` that safely handles division by zero and invalid operators.
* **Concepts:** `Result<T, E>`, `Option<T>`, `Ok` / `Err`, and propagating errors with the `?` operator.

---

## Phase 4: Collections & Mini CLI Apps

### 12. Mean, Median, and Mode
* **Goal:** Given a `Vec<i32>`, calculate and print the mean, median, and mode.
* **Concepts:** Sorting vectors (`.sort()`), integer indexing, and frequency counting with `std::collections::HashMap` (`.entry().or_insert(0)`).

### 13. Text-Based Employee Directory
* **Goal:** Create a CLI loop that accepts commands like `"Add Sally to Engineering"` or `"List Engineering"` and stores records in memory.
* **Concepts:** `HashMap<String, Vec<String>>`, string splitting, ownership when inserting into collections, and sorting output.

### 14. Mini `grep` File Searcher
* **Goal:** Accept a search query and a file path from command-line arguments, read the file, and print every line containing the query.
* **Concepts:** `std::env::args`, `std::fs::read_to_string`, error handling in `main()`, and iterator filtering (`.lines().filter(...)`).

### 15. Persistent CLI To-Do List
* **Goal:** Build a command-line task manager (`add`, `list`, `done`, `remove`) that saves tasks to a local text file between runs.
* **Concepts:** File I/O (`std::fs`), parsing lines into custom `struct`s, `enum` commands, and combining everything you've learned.

---

## Recommended Interactive Practice Resources
* **Rustlings:** Small, broken Rust programs you fix locally in your terminal to learn syntax and compiler errors step by step.
* **100 Exercises to Learn Rust:** A structured, test-driven curriculum built around Rust's type system and ownership rules.
* **Rust by Example:** Runnable browser examples with short exercises covering every standard library feature.
