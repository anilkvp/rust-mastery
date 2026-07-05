# Day 5 — Interior Mutability: Cell, RefCell & Friends (Simple Edition)

**Goal:** Yesterday you used `RefCell` as a black box. Today it gets fully explained. You'll learn how to change data that's *shared* — something Day 2's rules seemed to forbid — and when each tool is the right one. The mini-project is a cache that remembers expensive results so it never computes them twice. Budget ~1.5–2 hours.

Work in `days/day05-interior-mutability`. Clippy-on-save on.

---

## The puzzle we're solving today

Remember Day 2's rule: **either one writer, or many readers — never both.** And Day 4: an `Rc` lets many owners *read* shared data, but not change it.

But real programs need to change shared data all the time. A cache shared by several parts of your code needs to add new entries. A counter needs to go up. How?

The answer is **interior mutability**: a small set of types that let you change what's inside even when you only have a shared (`&`) reference to them. They don't break Day 2's rule — they *move the check from compile time to runtime*. Instead of the compiler proving you follow the rule, these types check it while the program runs.

Think of it like this: normally the compiler is a strict bouncer checking IDs at the door. Interior mutability types are a bouncer *inside* the club who checks as people try to do things. Same rule enforced — just a different moment.

There are three tools. Let's go one at a time.

---

## 1. `Cell<T>` — "swap the whole value in and out"

`Cell` is the simplest. It holds a value, and it lets you **replace the whole value** or **copy it out** — but never lets you borrow what's inside. Because you never get a reference to the interior, there's nothing that could alias, so it's perfectly safe.

```rust
use std::cell::Cell;

let counter = Cell::new(0);

counter.set(counter.get() + 1);  // get a copy, add one, set it back
counter.set(counter.get() + 1);

println!("{}", counter.get());   // 2
```

Notice we never wrote `&mut`. `counter` is not even declared `mut`. Yet the value inside changed. That's interior mutability.

`Cell` works best with small `Copy` types — numbers, bools, small enums. You can't borrow the inside, so it's only convenient when copying the value out is cheap.

**Use `Cell` for:** counters, flags, small settings that change — especially inside a struct you only have a `&` to.

---

## 2. `RefCell<T>` — "borrow the inside, checked at runtime"

`Cell` won't let you borrow the inside. But sometimes you *need* to — to change a `Vec` or `String` in place, for example. That's `RefCell`.

`RefCell` lets you borrow what's inside, and it **enforces Day 2's rule at runtime**:
- `.borrow()` gives you a shared (read) borrow. You can have many at once.
- `.borrow_mut()` gives you an exclusive (write) borrow. Only one, and no readers at the same time.

```rust
use std::cell::RefCell;

let list = RefCell::new(vec![1, 2, 3]);

list.borrow_mut().push(4);          // borrow mutably, change it
println!("{:?}", list.borrow());     // borrow to read: [1, 2, 3, 4]
```

Again — `list` isn't `mut`, and we never used `&mut`. The `RefCell` handled it.

**The catch — it can panic.** Because the check happens at runtime, *breaking* the rule doesn't fail to compile; it **crashes the program**:

```rust
let cell = RefCell::new(5);
let a = cell.borrow_mut();
let b = cell.borrow_mut();   // PANIC at runtime: already mutably borrowed
```

This is the trade-off. The compiler can't help you, so you have to be careful — keep your borrows short, and don't hold a `borrow_mut()` while doing something that might borrow again. A common fix is to put the borrow in a small `{ }` scope so it's released quickly:

```rust
{
    let mut guard = cell.borrow_mut();
    *guard += 1;
}  // borrow released here
let read = cell.borrow();  // now this is fine
```

**Use `RefCell` for:** changing non-`Copy` data (Vecs, Strings, structs) behind a shared reference. Very often paired with `Rc` (as in yesterday's tree) to get *shared, mutable* data on a single thread.

> **The famous combo:** `Rc<RefCell<T>>` = "many owners, and any of them can change it." `Rc` gives the sharing, `RefCell` gives the mutability. You'll see this pattern constantly.

---

## 3. `OnceCell` & `LazyLock` — "set it once, the first time it's needed"

Sometimes you have a value that's expensive to create and you want to build it **once, lazily** — only when it's first used — then reuse it forever after.

`OnceCell` is a cell you can write to exactly once:

```rust
use std::cell::OnceCell;

let config = OnceCell::new();
let value = config.get_or_init(|| {
    println!("computing config...");  // this runs only the FIRST time
    expensive_setup()
});
// every later get_or_init returns the stored value without recomputing
```

`LazyLock` (in `std::sync`) is the even-more-convenient version for global values — perfect for a setting or table you want available everywhere, built on first use:

```rust
use std::sync::LazyLock;

static GREETING: LazyLock<String> = LazyLock::new(|| {
    String::from("hello, built on first access")
});

// GREETING is created the first time you touch it, then reused.
```

**Use these for:** values that are expensive to build, should be built once, and then read many times — config, lookup tables, compiled regexes.

---

## 4. Quick reference card

| Tool | Lets you... | Can it panic? | Best for |
|---|---|---|---|
| `Cell<T>` | swap/copy the whole value | no | small `Copy` values, counters, flags |
| `RefCell<T>` | borrow the inside (read or write) | **yes**, if you break the borrow rule | Vecs/Strings/structs behind `&` |
| `OnceCell` / `LazyLock` | set once, lazily | no | expensive-to-build, read-many values |

All three are **single-threaded**. The thread-safe versions (`Mutex`, `RwLock`, `OnceLock`) come in Week 3 — same ideas, safe across threads.

---

## 5. Mini-Project — A Memoizing Cache (the main event, ~50 min)

"Memoization" means: remember the answer so you never compute it twice. We'll build a cache that takes a slow function and an input, computes the answer the first time, stores it, and returns the stored answer instantly on every repeat.

The trick: the cache needs to *change* (add new entries) even when several parts of the code only have a `&` to it. That's exactly what `RefCell` is for.

### Part A — the cache

```rust
// days/day05-interior-mutability/src/lib.rs
use std::cell::RefCell;
use std::collections::HashMap;

/// Remembers the result of a slow function so repeats are instant.
/// `F` is the function we're caching, e.g. an expensive calculation.
pub struct Memo<F> {
    func: F,
    // RefCell so we can add entries through a shared &self.
    cache: RefCell<HashMap<u64, u64>>,
}

impl<F: Fn(u64) -> u64> Memo<F> {
    pub fn new(func: F) -> Self {
        Self { func, cache: RefCell::new(HashMap::new()) }
    }

    /// Get the result for `arg`. Computes it once, then reuses the stored value.
    /// Note: takes &self (shared!), yet still updates the cache — thanks to RefCell.
    pub fn get(&self, arg: u64) -> u64 {
        // First, check if we already have it. Keep this borrow short.
        if let Some(&cached) = self.cache.borrow().get(&arg) {
            return cached;
        }
        // Not cached: compute it (the borrow above has ended).
        let result = (self.func)(arg);
        // Now store it. New mutable borrow — no overlap with the read above.
        self.cache.borrow_mut().insert(arg, result);
        result
    }

    pub fn cached_count(&self) -> usize {
        self.cache.borrow().len()
    }
}
```

> **Watch the borrows.** Notice the read borrow (`self.cache.borrow()`) fully finishes — the `if let` block ends — *before* we ever call `borrow_mut()`. If you tried to hold the read borrow and call `borrow_mut()` at the same time, `RefCell` would **panic at runtime**. This is the discipline `RefCell` demands. Keeping each borrow on its own line, in its own short scope, is how you stay safe.

### Part B — prove it only computes once

We'll use a `Cell<u32>` as a call-counter to *prove* the slow function runs only once per input.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn computes_once_then_reuses() {
        let calls = Cell::new(0);

        let memo = Memo::new(|x: u64| {
            calls.set(calls.get() + 1);  // count how many times we actually compute
            x * x
        });

        assert_eq!(memo.get(5), 25);   // computes
        assert_eq!(memo.get(5), 25);   // cached — no compute
        assert_eq!(memo.get(5), 25);   // cached
        assert_eq!(calls.get(), 1);    // PROOF: computed only once for input 5

        assert_eq!(memo.get(6), 36);   // new input — computes
        assert_eq!(calls.get(), 2);    // now twice total
        assert_eq!(memo.cached_count(), 2);
    }

    #[test]
    fn different_inputs_cached_separately() {
        let memo = Memo::new(|x: u64| x + 100);
        assert_eq!(memo.get(1), 101);
        assert_eq!(memo.get(2), 102);
        assert_eq!(memo.get(1), 101); // still cached
        assert_eq!(memo.cached_count(), 2);
    }
}
```

The `assert_eq!(calls.get(), 1)` line is the heart of it: it *proves* memoization worked. The slow function ran exactly once for input 5, even though we asked three times. And notice the test itself uses a `Cell` for interior mutability — the closure changes `calls` while only holding a `&` to it.

### Part C — a global config with `LazyLock`

Add a global setting that's built once, the first time it's read:

```rust
use std::sync::LazyLock;

/// Built lazily on first access, then reused forever.
pub static APP_NAME: LazyLock<String> = LazyLock::new(|| {
    // imagine this reads an env var or a file — expensive, do it once
    String::from("rust-mastery-app")
});

#[cfg(test)]
mod config_tests {
    use super::*;
    #[test]
    fn lazy_config_works() {
        assert_eq!(&*APP_NAME, "rust-mastery-app");
        assert_eq!(APP_NAME.len(), 16); // touched again — same value, not rebuilt
    }
}
```

Run everything:

```bash
cargo test -p day05-interior-mutability
cargo clippy -p day05-interior-mutability
```

---

## 6. Stretch Goals (optional)

- **Make it generic over the key/value types** instead of just `u64`: `Memo<K, V, F>` where `K: Eq + Hash + Clone` and `V: Clone`. Notice the bounds you need and why (`Clone` because you return a copy of the stored value).
- **Trigger a panic on purpose:** write a test that holds `borrow()` and calls `borrow_mut()` at the same time, watch it panic, then fix it. *Feeling* the panic teaches the rule better than reading about it.
- **Count cache hits vs misses:** add two `Cell<u32>` fields and a `stats()` method.

---

## Day 5 — Definition of Done

- [ ] You can say in one sentence each what `Cell`, `RefCell`, and `LazyLock` are for
- [ ] You understand that interior mutability moves Day 2's rule from compile-time to **runtime** — and that `RefCell` can therefore panic
- [ ] The `Memo` cache compiles and `computes_once_then_reuses` passes (proving memoization with a `Cell` counter)
- [ ] The `LazyLock` global works
- [ ] (Bonus) You deliberately caused and then fixed a `RefCell` double-borrow panic
- [ ] Tests green, clippy clean
- [ ] README "key takeaway" row updated

**Key takeaway in one line:** *Interior mutability (`Cell`, `RefCell`) lets you change shared data behind a `&` reference by checking the borrow rule at runtime instead of compile time — powerful, but `RefCell` can panic if you break the rule.* Tomorrow (Day 6) we handle errors like a professional: `Result`, the `?` operator, and the two crates (`thiserror` and `anyhow`) every real Rust project uses.
