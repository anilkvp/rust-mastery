# Day 1 — Ownership, Move Semantics & Copy/Clone (Expanded Lesson)

**Goal:** Stop *fighting* the move checker and start *predicting* it. By the end of today you can look at any line and say whether it moves, copies, or borrows — before the compiler tells you. You'll also know the three `std::mem` functions that get you out of 90% of "cannot move out of borrowed content" jams. Budget ~1.5–2 hours: ~45 min reading + the `Stack<T>` exercise.

Work in `days/day01-ownership` (you created it Day 0). Keep clippy-on-save running — it'll comment on your code as you type.

---

## 1. The One Rule Everything Comes From (10 min)

Every value in Rust has exactly **one owner**. When the owner goes out of scope, the value is dropped (its memory freed, its `Drop` run). That's the whole model. Borrowing, moves, lifetimes — all of it exists to enforce or relax this single rule without a garbage collector.

Why this rule and not GC? Because "one owner, freed at end of scope" means the compiler knows *statically* exactly when every value dies. No runtime, no pauses, no double-frees, no use-after-free. The cost is that **you** have to make ownership explicit — and that's what the first week is really teaching.

```rust
fn main() {
    let s = String::from("hello"); // s owns the heap buffer
} // s goes out of scope -> String::drop runs -> buffer freed. Automatic, deterministic.
```

Mental model to lock in: a `String` is a 3-word *handle* on the stack — `(pointer, length, capacity)` — pointing at a heap buffer. The handle is what you own and move around; the buffer is what gets freed. Hold this picture; everything below is a consequence of it.

---

## 2. Move Semantics (12 min)

Assigning or passing a non-`Copy` value **moves** it: ownership transfers, and the source is no longer usable.

```rust
let s1 = String::from("hi");
let s2 = s1;            // the 3-word handle is copied; both would point at the same buffer...
// println!("{s1}");    // ERROR: borrow of moved value `s1`
println!("{s2}");       // fine
```

Why is `s1` invalidated? If both `s1` and `s2` were usable, both would try to free the *same* buffer at scope end — a double-free. Rust prevents this by statically marking `s1` as moved-from. This is why a move is "free": it's a shallow copy of the handle (3 words), not the buffer. The compiler just forbids touching the original afterward.

The exact same thing happens across function calls:

```rust
fn consume(s: String) { println!("got {s}"); } // takes ownership

fn main() {
    let s = String::from("data");
    consume(s);          // s is MOVED into the function
    // println!("{s}");  // ERROR: s was moved
}
```

If `consume` needed to give it back, it would return it (`fn consume(s: String) -> String`). But the idiomatic answer is usually "don't take ownership if you only need to read" — take `&str` instead. That's tomorrow's topic; today, *feel* the move.

> **Partial moves** are a sharp edge worth meeting now. You can move one field out of a struct, leaving the rest:
> ```rust
> struct Pair { a: String, b: String }
> let p = Pair { a: "x".into(), b: "y".into() };
> let a = p.a;          // moves p.a out
> // let whole = p;     // ERROR: can't use `p` as a whole — it's partially moved
> println!("{}", p.b);  // but p.b is still readable!
> ```
> The compiler tracks moved-ness per field. This surprises people; now it won't surprise you.

---

## 3. Copy vs Clone — They Are Not the Same Thing (12 min)

This is the distinction that separates people who *guess* from people who *know*.

**`Copy`** = "duplicating this is just copying bytes, and it's cheap and safe." Types that are `Copy` are *never moved* — assignment copies them and the original stays valid. Integers, floats, `bool`, `char`, and tuples/arrays of `Copy` types are `Copy`.

```rust
let x = 5;
let y = x;        // COPY — x is still usable because i32: Copy
println!("{x} {y}"); // both fine
```

**`Clone`** = "I can produce a duplicate, but it might be expensive and I want it to be explicit." You call `.clone()` deliberately. `String`, `Vec<T>`, `HashMap` — all `Clone` but not `Copy`, because duplicating them means a heap allocation, which should never happen silently.

```rust
let s1 = String::from("hi");
let s2 = s1.clone(); // explicit deep copy — new heap buffer
println!("{s1} {s2}"); // both fine, two separate buffers
```

**The rule:** every `Copy` type is also `Clone` (Copy is a supertrait of Clone), but not vice versa. A type can be `Copy` only if *all* its fields are `Copy` and it does **not** implement `Drop` — because if it owns a resource that needs cleanup, silently bit-copying it would cause a double-free, exactly the thing the move system prevents.

When you `#[derive(Clone, Copy)]` on your own type, you're asserting "this is a plain value, cheap to duplicate, owns nothing that needs cleanup." Deriving `Copy` on something with a `String` field won't compile — and that's the compiler protecting you, not getting in your way.

```rust
#[derive(Clone, Copy)] // OK: both fields are Copy
struct Point { x: f64, y: f64 }

#[derive(Clone)]       // Clone only — String isn't Copy
struct User { name: String, id: u32 }
// adding Copy here is a COMPILE ERROR, and rightly so
```

> **`clone()` is not a crime — but reflexive cloning is.** Beginners scatter `.clone()` to silence the borrow checker. The professional move is to first ask "can I borrow instead?" Clone when you genuinely need a second independent owner; borrow when you just need to look. Week 1's whole arc is learning to tell these apart. Clippy will nudge you (`clippy::redundant_clone`).

---

## 4. The Escape Hatches: `std::mem::{take, replace, swap}` (10 min)

You will hit this error constantly: **"cannot move out of `self.field` which is behind a mutable reference."** You have `&mut self`, you want to move a field out, but moving would leave the struct with a hole — illegal. Three functions solve this by always leaving a *valid* value behind:

```rust
use std::mem;

let mut s = String::from("old");

// swap: exchange two values, no clone
let mut other = String::from("new");
mem::swap(&mut s, &mut other);   // s="new", other="old"

// replace: set new value, RETURN the old one
let old = mem::replace(&mut s, String::from("newest")); // old="new", s="newest"

// take: replace with Default::default(), return the old one
let taken = mem::take(&mut s);   // taken="newest", s="" (String's default)
```

`mem::take` is the star — it's how you move a field out of `&mut self` while leaving a valid default in its place. You'll use it in the exercise. Real-world example you'll see again on Day 19 (the actor pattern) and in any state machine:

```rust
struct Buffer { data: Vec<u8> }
impl Buffer {
    // Hand out the data, reset self to empty — no clone, no borrow error.
    fn drain(&mut self) -> Vec<u8> {
        mem::take(&mut self.data)
    }
}
```

Without `mem::take`, that method would force you to clone the Vec or restructure ownership. With it, it's a zero-cost handoff. Internalize this; it's one of the five patterns you'll see over and over.

---

## 5. Drop Order (6 min)

Values drop in **reverse order of declaration** (last declared, first dropped — LIFO, like unwinding a stack). Struct fields drop in **declaration order** (first field first). You rarely need to think about this until you have guards or resources whose cleanup order matters — which is exactly Day 7's topic (`Drop` and RAII). For today, just verify you can predict it:

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("dropping {}", self.0); }
}

fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
} // prints "dropping b" then "dropping a"
```

Run this. Predicting the output *before* you run it is the small daily rep that builds the mental model.

---

## 6. Exercise — Generic `Stack<T>` (the main event, ~45 min)

Build a `Stack<T>` backed by a `Vec<T>`, then a consuming reverse function. The point isn't the data structure (it's trivial) — it's making **deliberate** ownership choices and justifying each in comments.

### Requirements

1. `struct Stack<T>` wrapping a `Vec<T>`.
2. Methods:
   - `fn new() -> Self`
   - `fn push(&mut self, item: T)`
   - `fn pop(&mut self) -> Option<T>` — returns ownership of the popped item
   - `fn peek(&self) -> Option<&T>` — borrows, does **not** move
   - `fn peek_mut(&mut self) -> Option<&mut T>` — exclusive borrow
   - `fn len(&self) -> usize` and `fn is_empty(&self) -> bool`
3. A free function `fn into_reversed<T>(stack: Stack<T>) -> Vec<T>` that **consumes** the stack and returns its elements in reverse order — **without cloning any `T`** (so it must work even when `T` is not `Clone`).
4. Add `#[derive(...)]`s deliberately and write a one-line comment justifying each.
5. Tests proving: push/pop ordering (LIFO), peek doesn't consume, peek_mut can mutate in place, and reversal works on a non-`Clone` type.

### Guiding questions (answer these in comments — this is the real exercise)

- Why does `pop` return `Option<T>` (owned) but `peek` return `Option<&T>` (borrowed)? What would break if `peek` returned `T`?
- Why can't you `#[derive(Copy)]` on `Stack<T>`?
- In `into_reversed`, how do you get owned `T`s out of the Vec to reverse them without cloning? (Hint: `Vec` has an `into_iter()` that *moves* elements out, and iterators have `.rev()`.)
- For the non-`Clone` test, what's the simplest type that isn't `Clone`? (Hint: a struct you *don't* derive `Clone` on.)

### Starter scaffold

```rust
// days/day01-ownership/src/lib.rs  (make it a lib so tests are clean)

/// A LIFO stack. Derives chosen deliberately:
#[derive(Debug)]        // so tests can assert_eq!/print. Always cheap, always useful.
#[derive(Clone)]        // Clone *only if T: Clone* — derive adds that bound automatically.
// NOT Copy: a Vec owns a heap buffer; Copy would mean silent double-free risk.
// NOT Default-derived here on purpose — we write new() by hand to show intent.
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item); // item is MOVED into the Vec — caller loses ownership
    }

    pub fn pop(&mut self) -> Option<T> {
        // returns OWNED T: we transfer the element out of the stack to the caller
        self.items.pop()
    }

    pub fn peek(&self) -> Option<&T> {
        // returns a BORROW: caller looks without taking ownership, stack stays intact
        self.items.last()
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        // exclusive borrow: caller may mutate the top in place
        self.items.last_mut()
    }

    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}

// Consumes the stack (note: `stack`, not `&stack`) and returns reversed elements.
// No `T: Clone` bound -> we are NOT allowed to clone; we must MOVE elements out.
pub fn into_reversed<T>(stack: Stack<T>) -> Vec<T> {
    // into_iter() moves each T out of the Vec; rev() reverses; collect() rebuilds.
    stack.items.into_iter().rev().collect()
}
```

> Note `into_reversed` reaches into `stack.items` — that works only because the function is in the same module as the struct (private-field access). If you put it elsewhere, you'd add a `into_vec(self) -> Vec<T>` method on `Stack` instead. Worth trying both to feel the encapsulation boundary.

### Tests to write

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_is_lifo() {
        let mut s = Stack::new();
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn peek_does_not_consume() {
        let mut s = Stack::new();
        s.push("a");
        let top: Option<&&str> = s.peek();
        assert_eq!(top, Some(&"a"));
        assert_eq!(s.len(), 1); // still there — peek borrowed, didn't move
    }

    #[test]
    fn peek_mut_mutates_in_place() {
        let mut s = Stack::new();
        s.push(10);
        if let Some(top) = s.peek_mut() {
            *top += 5;
        }
        assert_eq!(s.pop(), Some(15));
    }

    #[test]
    fn reverse_works_on_non_clone_type() {
        // A type that is deliberately NOT Clone, to prove into_reversed never clones.
        #[derive(Debug, PartialEq)]
        struct NoClone(i32);

        let mut s = Stack::new();
        s.push(NoClone(1));
        s.push(NoClone(2));
        s.push(NoClone(3));

        let reversed = into_reversed(s);
        assert_eq!(reversed, vec![NoClone(3), NoClone(2), NoClone(1)]);
    }
}
```

Run it:

```bash
cargo test -p day01-ownership
cargo clippy -p day01-ownership
```

If the `reverse_works_on_non_clone_type` test compiles and passes, you've *proven* your function moves rather than clones — the compiler is your witness. That's the day's real lesson: in Rust, you can make ownership guarantees the type system enforces for you.

---

## 7. Stretch Goals (optional, if you have time)

- **`mem::take` rep:** add `fn drain(&mut self) -> Vec<T>` that empties the stack and returns all items, leaving the stack usable (empty) afterward. Use `std::mem::take` on the inner Vec. Write a test that drains, asserts the result, then pushes again to prove the stack is still valid.
- **`Default` properly:** implement `Default for Stack<T>` (or derive it) and notice it requires no `T: Default` bound — an empty stack needs nothing from `T`. Compare with what deriving would generate via `cargo expand -p day01-ownership`.
- **IntoIterator:** implement `IntoIterator for Stack<T>` so users can `for item in stack`. This is a Day-12 topic, but doing a tiny version now plants the seed.

---

## Day 1 — Definition of Done

- [ ] `Stack<T>` compiles with deliberately chosen, commented derives
- [ ] `pop` returns owned `T`, `peek` returns `&T`, `peek_mut` returns `&mut T` — and you can explain why each is correct
- [ ] `into_reversed` works on a non-`Clone` type (compiler-proven no cloning)
- [ ] All tests green; clippy clean
- [ ] You wrote answers to the four guiding questions in comments
- [ ] You can predict the drop-order example's output before running it
- [ ] README table updated with Day 1's "key takeaway"

**Key takeaway to internalize:** *Owned (`T`) vs shared (`&T`) vs exclusive (`&mut T`) is a deliberate API decision on every single method.* `pop` gives the item away; `peek` lends it. Tomorrow (Day 2) we go deep on the borrowing side — split borrows, and how to mutate one field while reading another without the borrow checker stopping you.
