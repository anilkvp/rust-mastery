# Day 2 — Borrowing Deep Dive & the Borrow Checker's Real Rules (Expanded Lesson)

**Goal:** Yesterday you learned to predict moves. Today you learn to predict *borrows* — and to stop reaching for `.clone()` when the real fix is restructuring. By the end you'll understand the borrow checker's actual rule (it's one sentence), why `&mut` means "exclusive" not just "mutable," and the four concrete techniques — split borrows, `split_at_mut`, index-based access, and scope tightening — that resolve almost every borrow error without cloning. Budget ~1.5–2 hours.

Work in `days/day02-borrowing`. Keep clippy-on-save on.

---

## 1. The Actual Rule (8 min)

The entire borrow checker enforces one invariant:

> **At any given time, you can have *either* one mutable reference *or* any number of immutable references to a value — never both.**

Read it as **shared XOR mutable**. Not "one writer," but "writing and any other access are mutually exclusive." This is the same idea that prevents data races in concurrent code (Week 3) — here it's enforced at compile time even in single-threaded code, because the same aliasing bugs (a reference pointing at data that got reallocated or freed) happen single-threaded too.

A concrete example of *why* this rule exists, not just what it is:

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];     // immutable borrow of an element
v.push(4);             // ERROR: needs &mut v, but `first` still borrows v
println!("{first}");
```

This looks harmless, but `push` might **reallocate** the Vec's buffer when it grows — moving everything to a new address. `first` would then be a dangling pointer into freed memory. In C++ this compiles and is a classic use-after-free. Rust rejects it at compile time. The borrow checker isn't being pedantic; it's catching a real bug class.

> **`&mut` = exclusive, not "mutable."** This reframing fixes most confusion. `&mut T` doesn't primarily mean "I will write" — it means "I have *exclusive* access; nothing else can even read this right now." That's why you can't have a `&mut` and a `&` at the same time even if you never write through the `&mut`. The compiler reasons about access exclusivity, not your intent to mutate.

---

## 2. Reborrowing & Why Passing `&mut` Twice Works (8 min)

If `&mut` is exclusive, how can you call two methods that each take `&mut self`?

```rust
let mut s = String::from("hi");
s.push_str(" there"); // takes &mut self
s.push('!');          // takes &mut self AGAIN — why is this fine?
```

Because each call **reborrows**: the borrow is created, used for the duration of the call, and released when the call returns. The exclusive borrow doesn't outlive the expression that needs it. Reborrowing is mostly automatic and invisible — but knowing it's happening explains why sequential `&mut` calls are fine while *simultaneous* ones aren't:

```rust
fn process(a: &mut i32, b: &mut i32) { *a += *b; }

let mut x = 5;
// process(&mut x, &mut x); // ERROR: cannot borrow `x` mutably twice at once
```

Two `&mut` to the *same* value, alive at the *same* time — that's the violation. Sequential reborrows are fine; simultaneous aliasing `&mut` is not.

---

## 3. Non-Lexical Lifetimes — Borrows End at Last Use (8 min)

A borrow lasts until its **last use**, not until the end of the enclosing block. This is "NLL" (non-lexical lifetimes), and it's why a lot of code that *looks* like it should fail actually compiles:

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];
println!("{first}");   // last use of `first` — borrow ends HERE
v.push(4);             // fine! no live borrow anymore
```

Move the `println!` *below* the `push` and it breaks (that's §1's example). The borrow's lifespan is "introduction to last use," and the checker is precise about it. Practical upshot: **you can often fix a borrow error just by moving the conflicting line, or by introducing a scope** so the borrow ends sooner. You'll use this constantly.

```rust
let mut map = std::collections::HashMap::new();
map.insert("k", 1);

let value = map.get("k").copied(); // borrow of map ends after .copied() (i32 is Copy)
map.insert("k2", 2);               // fine — no live borrow of map
println!("{value:?}");
```

---

## 4. The Big One: Split Borrows (12 min)

Here's the error that sends people reflexively to `.clone()`:

```rust
struct Player { name: String, score: u32, history: Vec<u32> }

impl Player {
    fn record(&mut self) {
        // Want: read self.score, push it into self.history
        let s = self.score;          // copy the score out first
        self.history.push(s);        // now mutate a different field — fine
    }
}
```

That works because `score` is `Copy` so we copy it out before touching `history`. But what if you need to borrow two fields at once, one mutably?

```rust
struct Editor { buffer: String, cursor: usize }

impl Editor {
    fn bad(&mut self) {
        let ch = &self.buffer;        // immutable borrow of buffer
        self.cursor += ch.len();      // mutable borrow of cursor — DIFFERENT field
    }                                  // ...does this compile?
}
```

**It does** — and this is the key insight of the day: the borrow checker understands **disjoint fields**. Borrowing `self.buffer` and `self.cursor` separately is allowed because they're different pieces of memory; they don't alias. The compiler tracks borrows *per field*, not per whole struct, when you access fields directly.

The trap is **methods**. This fails:

```rust
impl Editor {
    fn len_of_buffer(&self) -> usize { self.buffer.len() }
    fn broken(&mut self) {
        let n = self.len_of_buffer(); // borrows ALL of &self...
        self.cursor += n;             // ...but n is already computed, so actually fine here
    }
    fn really_broken(&mut self) {
        // can't call a &self method and hold its result reference while taking &mut self
        let first_char = self.buffer.chars().next(); // borrow of self.buffer (via self)
        // self.clear_buffer();        // would need &mut self while `first_char`'s borrow concerns buffer
        first_char
    }
}
```

A method call borrows the *whole* `self`, because the compiler can't see inside the method signature to know it only touches one field. **The fix:** access the fields directly (split borrow), or use the `split_at_mut` family, or restructure so the method takes only the field it needs (`fn helper(buffer: &str, cursor: &mut usize)`). Passing individual fields instead of `&mut self` is the most underused borrow-checker fix there is.

---

## 5. Splitting a Collection: `split_at_mut` (8 min)

You can't take two `&mut` into the same `Vec` by indexing — the compiler can't prove the indices differ:

```rust
let mut v = vec![1, 2, 3, 4];
// let a = &mut v[0];
// let b = &mut v[1];   // ERROR: second mutable borrow of v
```

The standard library gives you `split_at_mut`, which splits a slice into two non-overlapping mutable halves the compiler *can* prove are disjoint:

```rust
let mut v = vec![1, 2, 3, 4];
let (left, right) = v.split_at_mut(2); // left = [1,2], right = [3,4], both &mut
left[0] += 10;
right[1] += 20;
// v is now [11, 2, 3, 24]
```

Internally `split_at_mut` uses `unsafe` (you'll implement it yourself on Day 22!) — but it exposes a 100% safe API. For mutating multiple distinct elements at once, also know `iter_mut()` (mutable iteration) and `get_many_mut` (newer std) for disjoint indices.

---

## 6. The Decision Tree: How to Fix a Borrow Error WITHOUT Cloning (5 min)

When you hit a borrow error, walk this in order — clone is the *last* resort, not the first:

1. **Can the borrow end sooner?** Move the conflicting line, or wrap the borrow in a `{ }` scope so NLL releases it. (§3)
2. **Are the two borrows actually disjoint fields?** Access fields directly instead of through a `&self`/`&mut self` method. (§4)
3. **Do you need two `&mut` into one collection?** `split_at_mut`, `iter_mut`, or `get_many_mut`. (§5)
4. **Can you copy out a small `Copy` value first?** `let s = self.score;` then mutate freely. (§4 opener)
5. **Can you restructure the function** to take individual fields (`fn f(a: &str, b: &mut Vec<u32>)`) instead of `&mut self`?
6. **Use indices instead of references** — store a `usize` index, look the element up again when you need it. (You'll do this in the exercise.)
7. **Only now** consider `.clone()` — and if you do, leave a comment explaining why a borrow wasn't possible.

Tape this to your monitor for Week 1. Almost every "fight" with the borrow checker is steps 1–6 in disguise.

---

## 7. Exercise — In-Memory `Library` (the main event, ~50 min)

Build a `Library` of `Book`s and implement methods that force you through real borrow conflicts. **Rule: no `.clone()` of a `Book` anywhere.** Solve every borrow error with §6 techniques and comment which one you used.

### Requirements

```rust
#[derive(Debug)]
pub struct Book {
    pub id: u32,
    pub title: String,
    pub author: String,
    pub checked_out: bool,
    pub times_borrowed: u32,
}

#[derive(Debug, Default)]
pub struct Library {
    books: Vec<Book>,
}
```

Implement on `Library`:

1. `fn add(&mut self, book: Book)` — moves a book in.
2. `fn find_by_author(&self, author: &str) -> Vec<&Book>` — returns **borrows**, no cloning. (Forces you to think about the lifetime tie between the returned refs and `&self`.)
3. `fn checkout(&mut self, id: u32) -> Result<(), String>` — find the book by id, set `checked_out = true`, increment `times_borrowed`. Return `Err` if not found or already out.
4. `fn return_book(&mut self, id: u32) -> Result<(), String>`.
5. **The hard one:** `fn copy_author_from_to(&mut self, src_id: u32, dst_id: u32)` — read the `author` of the book with `src_id` and write it into the book with `dst_id`. You need to **read one element and mutate another in the same Vec**. This is the §4/§5/§6 problem in the flesh. Solve it without cloning the whole book and ideally without cloning the author `String` more than necessary — and comment your approach.

### Guiding questions (answer in comments)

- In `find_by_author`, why does the returned `Vec<&Book>` borrow `&self` for as long as the caller holds it? (What stops the library from being mutated while those refs are alive?)
- In `copy_author_from_to`, why can't you write `let src = &self.books[i]; let dst = &mut self.books[j];` directly? What does the compiler not know?
- Which §6 technique did you use for the hard method, and was there more than one valid approach?

### Hints for `copy_author_from_to` (try first, peek if stuck)

<details>
<summary>Approach A — indices + clone only the String (acceptable: it's a field, not a Book)</summary>

Find both indices first, then read the author (cloning just the `String` is fine — the rule was no cloning *Books*), then write it. The two `&mut`/`&` borrows never overlap because the read fully completes before the write begins:

```rust
let src_i = self.books.iter().position(|b| b.id == src_id);
let dst_i = self.books.iter().position(|b| b.id == dst_id);
if let (Some(i), Some(j)) = (src_i, dst_i) {
    let author = self.books[i].author.clone(); // borrow of [i] ends on this line
    self.books[j].author = author;             // independent borrow of [j]
}
```
This is the pragmatic professional answer. Cloning one `String` is cheap and clear.
</details>

<details>
<summary>Approach B — zero String clone via split_at_mut</summary>

If you want to avoid even the String clone, get two disjoint `&mut Book` with `split_at_mut`, then `std::mem::swap` or move the author across. Requires handling `i < j` vs `i > j` ordering. More code, genuinely zero-clone — do this one as the stretch to feel `split_at_mut` on your own types:

```rust
// sketch: split the slice between the two indices so each half holds one book
let (lo, hi) = (i.min(j), i.max(j));
let (left, right) = self.books.split_at_mut(hi);
let a = &mut left[lo];
let b = &mut right[0];
// now `a` and `b` are two &mut Book the compiler proved are disjoint
```
</details>

### Tests to write

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Library {
        let mut lib = Library::default();
        lib.add(Book { id: 1, title: "Rust Book".into(), author: "Klabnik".into(),
                       checked_out: false, times_borrowed: 0 });
        lib.add(Book { id: 2, title: "Rustaceans".into(), author: "Gjengset".into(),
                       checked_out: false, times_borrowed: 0 });
        lib.add(Book { id: 3, title: "TRPL 2".into(), author: "Klabnik".into(),
                       checked_out: false, times_borrowed: 0 });
        lib
    }

    #[test]
    fn find_by_author_returns_borrows() {
        let lib = sample();
        let by_klabnik = lib.find_by_author("Klabnik");
        assert_eq!(by_klabnik.len(), 2);
        // these are &Book — proving no clone happened
        assert_eq!(by_klabnik[0].id, 1);
    }

    #[test]
    fn checkout_flips_state_and_counts() {
        let mut lib = sample();
        assert!(lib.checkout(1).is_ok());
        assert!(lib.checkout(1).is_err()); // already out
        let b = lib.find_by_author("Klabnik")[0];
        assert!(b.checked_out);
        assert_eq!(b.times_borrowed, 1);
    }

    #[test]
    fn copy_author_across_books() {
        let mut lib = sample();
        lib.copy_author_from_to(2, 1); // give book 1 the author of book 2
        let book1 = lib.find_by_author("Gjengset");
        assert_eq!(book1.len(), 2); // book 2 and now book 1
    }
}
```

Run:

```bash
cargo test -p day02-borrowing
cargo clippy -p day02-borrowing
```

The win condition: every method compiles, no `Book` is ever cloned, and you can name which §6 technique each tricky spot used.

---

## 8. Stretch Goals (optional)

- **Implement Approach B** (`split_at_mut`, zero String clone) for `copy_author_from_to` as a second method `copy_author_zero_clone`, handling both index orderings. This is the single best rep for internalizing disjoint mutable borrows before Day 22.
- **`find_by_author` mutably:** add `fn mark_all_by_author(&mut self, author: &str)` that sets `checked_out = true` for every matching book. Note you'll iterate with `iter_mut()` and the closure can't capture `author` in a conflicting way — feel how mutable iteration differs from the immutable version.
- **Introduce a deliberate error:** write the naive `let src = &self.books[i]; let dst = &mut self.books[j];` version, read the *full* compiler error (it's a good one — it explains exactly which borrow conflicts), then fix it. Reading these errors is the skill.

---

## Day 2 — Definition of Done

- [ ] All `Library` methods compile with **zero `Book` clones**
- [ ] `find_by_author` returns `Vec<&Book>` and you can explain the lifetime tie to `&self`
- [ ] `copy_author_from_to` works; you commented which §6 technique you used
- [ ] You wrote the naive two-borrow version, read the full error, and fixed it
- [ ] Tests green, clippy clean
- [ ] README "key takeaway" row updated

**Key takeaway to internalize:** *Most borrow-checker "fights" are really the compiler not being able to see that two borrows are disjoint.* Your job is to make disjointness visible to it — by accessing fields directly, splitting slices, copying out small values, or restructuring to pass individual fields. Reach for the decision tree (§6), not for `.clone()`. Tomorrow (Day 3) we make lifetimes explicit: annotations, elision, and a first look at variance — building a zero-copy tokenizer that holds references into a string without ever allocating.
