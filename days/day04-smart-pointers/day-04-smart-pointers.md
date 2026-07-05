# Day 4 — Smart Pointers: Box, Rc, Arc & Weak (Simple Edition)

**Goal:** Learn the four "smart pointers" that let you put data on the heap and share it. Today is lighter than the last three days — these tools are easier than lifetimes, and the ideas are mostly common sense once you see the pictures. Budget ~1.5 hours.

Work in `days/day04-pointers`. Keep clippy-on-save running.

---

## First, the one idea behind all of today

So far, every value had **one owner**. That's great, but sometimes one owner isn't enough. Two real situations:

1. You need to put something on the **heap** instead of the stack (because it's big, or its size isn't known until runtime).
2. You need **several owners** of the same data, and you don't know which one will finish last.

"Smart pointers" solve these. They're just normal types that hold a pointer and add a little extra behavior. There are four to learn, and each fixes a specific problem. We'll take them one at a time, slowly.

---

## 1. `Box<T>` — "put this one thing on the heap"

Think of `Box` as a cardboard box you ship a value to the heap in. You still own exactly one thing; it just lives on the heap now instead of the stack.

```rust
let b = Box::new(5);   // the number 5 now lives on the heap
println!("{b}");        // prints 5 — you use it just like the value itself
```

You barely notice it's there. So when would you actually reach for it? Three clear cases:

**Case 1 — A type that contains itself.** Imagine a linked list: each node holds the next node. Without a `Box`, the compiler can't figure out how big a node is (it would be infinitely large — a node containing a node containing a node...). A `Box` fixes this because a box is always the same size: it's just a pointer.

```rust
enum List {
    Cons(i32, Box<List>),   // "a number, then a boxed rest-of-the-list"
    Nil,                    // the end
}
```

Without the `Box`, this won't compile — the compiler literally says "recursive type has infinite size." The box gives it a fixed size.

**Case 2 — You want to store different types behind one interface.** A `Box<dyn SomeTrait>` lets you keep, say, different shapes in one `Vec`. (We cover this properly on Day 10 — just know `Box` is involved.)

**Case 3 — A value is genuinely huge** and you want to move a pointer around instead of copying lots of bytes. Rare; don't worry about it.

**Takeaway:** `Box` = one owner, but on the heap. Reach for it mainly for recursive types.

---

## 2. `Rc<T>` — "let several owners share one thing"

`Rc` stands for **Reference Counted**. Picture a shared Netflix account. Several people use it. Netflix keeps a count of how many are signed in. When the *last* person logs out, the account is closed.

`Rc` does the same with data: it keeps a count of how many owners there are. Each time you `clone` it, the count goes up by one. Each time an owner goes out of scope, the count goes down. When the count hits **zero**, the data is finally dropped.

The key thing: `clone`-ing an `Rc` does **not** copy the data. It just bumps the counter and hands you another pointer to the *same* data. Cheap.

```rust
use std::rc::Rc;

let a = Rc::new(String::from("shared text"));
println!("count = {}", Rc::strong_count(&a)); // 1

let b = Rc::clone(&a);   // not a deep copy! just +1 to the counter
println!("count = {}", Rc::strong_count(&a)); // 2

let c = Rc::clone(&a);
println!("count = {}", Rc::strong_count(&a)); // 3

drop(c);                  // one owner leaves
println!("count = {}", Rc::strong_count(&a)); // 2
```

So `a`, `b`, and `c` all point at the *same* `"shared text"`. It only gets cleaned up when all three are gone.

**When do you need this?** When a piece of data has several owners and you genuinely can't say which one should be "the" owner. A common example: a graph or tree where multiple parents point at the same child node.

**Important limit:** `Rc` only lets you **read** the shared data, not change it. (Why? Because if several owners could change it at once, you'd be back to the aliasing problems from Day 2.) To change shared data, you combine `Rc` with `RefCell` — which is tomorrow's topic (Day 5). For today, just share-and-read.

**Takeaway:** `Rc` = many owners, shared read-only data, freed when the last owner leaves. Single-threaded only.

---

## 3. `Arc<T>` — "the same as Rc, but safe across threads"

`Arc` is `Rc`'s twin for **multiple threads**. The "A" stands for **Atomic**, which just means the counting is done in a thread-safe way (so two threads bumping the count at the same time can't corrupt it).

The API is identical to `Rc` — same `clone`, same counting:

```rust
use std::sync::Arc;

let data = Arc::new(vec![1, 2, 3]);
let data2 = Arc::clone(&data);   // safe to send data2 to another thread
```

**The simple rule:**
- Single thread? Use `Rc` (it's a bit faster — no atomic overhead).
- Sharing across threads? Use `Arc`.

That's the whole decision. The Rust compiler even enforces it — if you try to send an `Rc` to another thread, it won't compile, and the error nudges you toward `Arc`. You'll use `Arc` constantly in Week 3 (concurrency). Today just meet it.

**Takeaway:** `Arc` = `Rc` that's safe to share between threads. Same idea, thread-safe counter.

---

## 4. `Weak<T>` — "point at something without keeping it alive"

Here's a problem that breaks `Rc`. Imagine a parent and a child that point at *each other*:

- Parent owns Child (so Parent has an `Rc` to Child).
- Child wants to point back at Parent (so Child has an `Rc` to Parent).

Now the counts can never reach zero. Parent's count stays at 1 because Child is holding it. Child's count stays at 1 because Parent is holding it. Neither is ever freed. This is a **reference cycle** — a memory leak. Two people each refusing to leave the room until the other one leaves first.

`Weak` breaks the deadlock. A `Weak` pointer says: *"I want to look at this thing, but I do NOT want to keep it alive."* It does **not** increase the strong count.

The rule of thumb for parent/child links:
- **Parent → Child:** use `Rc` (the parent should keep the child alive).
- **Child → Parent:** use `Weak` (the child should *not* keep the parent alive).

Because a `Weak` doesn't keep anything alive, the thing it points at might already be gone. So to use it, you call `.upgrade()`, which gives you an `Option`:

```rust
use std::rc::{Rc, Weak};

let parent = Rc::new(5);
let weak: Weak<i32> = Rc::downgrade(&parent);  // a non-owning pointer

// To use it, upgrade. If the parent is still alive, you get Some.
if let Some(strong) = weak.upgrade() {
    println!("parent still here: {strong}");
}

drop(parent);   // now the parent is gone
assert!(weak.upgrade().is_none());  // upgrade now returns None — safe!
```

`Weak` is the tool that makes "child points back at parent" possible without leaking. That's exactly what the exercise builds.

**Takeaway:** `Weak` = a pointer that looks but doesn't own. Use it to break parent/child cycles. Always `.upgrade()` to a `Some`/`None` before using.

---

## 5. A tiny note on `Deref` (don't overthink this)

You may have noticed you can use a `Box<i32>` almost as if it *were* an `i32`, and an `Rc<String>` as if it were a `String`. That's thanks to a trait called `Deref`. It's what lets `*b` reach the value inside, and lets you call `String`'s methods directly on an `Rc<String>`.

You don't need to *implement* `Deref` today — just understand the convenience it gives you: smart pointers feel transparent, like the value is right there. We come back to writing your own `Deref` later. For now: that's why `box_of_string.len()` just works.

---

## 6. Quick reference card

| Pointer | Owners | Threads? | Can mutate? | Use it for |
|---|---|---|---|---|
| `Box<T>` | one | n/a | yes (if you have `&mut`) | recursive types, heap storage |
| `Rc<T>` | many | single only | no (read-only) | shared data, one thread |
| `Arc<T>` | many | multi-thread | no (read-only) | shared data across threads |
| `Weak<T>` | none (non-owning) | matches Rc/Arc | no | breaking parent/child cycles |

To *change* shared `Rc`/`Arc` data, you add `RefCell` (Day 5) or `Mutex` (Week 3). Today is share-and-read only.

---

## 7. Exercise — A Tree With Parent Links (the main event, ~45 min)

Build a tree where each node knows its children **and** can point back to its parent — without leaking memory. This is the classic exercise that makes `Rc` + `Weak` click.

### The shape

- A node owns its children with `Rc` (parent keeps children alive). ✅
- A node points back to its parent with `Weak` (child does NOT keep parent alive — no cycle). ✅
- We use `RefCell` around the children list just so we can add children after creating a node. (It's a sneak peek at Day 5 — for now, treat `RefCell` as "a box that lets me change what's inside even when shared." Use `.borrow()` to read and `.borrow_mut()` to change.)

### Scaffold

```rust
// days/day04-pointers/src/lib.rs
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
pub struct Node {
    pub value: i32,
    pub parent: RefCell<Weak<Node>>,    // points UP, doesn't own -> Weak
    pub children: RefCell<Vec<Rc<Node>>>, // points DOWN, owns -> Rc
}

impl Node {
    /// Make a new node with no parent and no children yet.
    pub fn new(value: i32) -> Rc<Node> {
        Rc::new(Node {
            value,
            parent: RefCell::new(Weak::new()), // empty weak = "no parent yet"
            children: RefCell::new(Vec::new()),
        })
    }

    /// Attach `child` under `parent`. Sets up BOTH links.
    pub fn add_child(parent: &Rc<Node>, child: &Rc<Node>) {
        // child gets a strong Rc, stored in parent's children list
        parent.children.borrow_mut().push(Rc::clone(child));
        // parent link is Weak so it doesn't create a cycle
        *child.parent.borrow_mut() = Rc::downgrade(parent);
    }

    /// How deep is this node? Root = 0, its child = 1, and so on.
    /// We walk UP via the weak parent links, upgrading each one.
    pub fn depth(self: &Rc<Node>) -> usize {
        let mut depth = 0;
        let mut current = Rc::clone(self);
        // upgrade() turns Weak into Option<Rc>. Some = parent alive, None = we're at the root.
        while let Some(parent) = current.parent.borrow().upgrade() {
            depth += 1;
            current = parent;
        }
        depth
    }
}
```

### What to verify (this is the real learning)

1. **The links work both ways:** a child can find its parent, a parent can list its children.
2. **No leak:** use `Rc::strong_count` and `Rc::weak_count` to prove the counts are what you'd expect. The parent's *strong* count should NOT be inflated by its children pointing back at it (because they use `Weak`).

### Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn child_can_find_its_parent() {
        let root = Node::new(1);
        let child = Node::new(2);
        Node::add_child(&root, &child);

        // child's parent, upgraded, should be the root (value 1)
        let found_parent = child.parent.borrow().upgrade().unwrap();
        assert_eq!(found_parent.value, 1);
    }

    #[test]
    fn parent_lists_its_children() {
        let root = Node::new(1);
        let a = Node::new(2);
        let b = Node::new(3);
        Node::add_child(&root, &a);
        Node::add_child(&root, &b);

        assert_eq!(root.children.borrow().len(), 2);
        assert_eq!(root.children.borrow()[0].value, 2);
    }

    #[test]
    fn depth_is_correct() {
        let root = Node::new(1);
        let mid = Node::new(2);
        let leaf = Node::new(3);
        Node::add_child(&root, &mid);
        Node::add_child(&mid, &leaf);

        assert_eq!(root.depth(), 0);  // root has no parent
        assert_eq!(mid.depth(), 1);
        assert_eq!(leaf.depth(), 2);
    }

    #[test]
    fn counts_prove_no_cycle() {
        let root = Node::new(1);
        let child = Node::new(2);
        Node::add_child(&root, &child);

        // root is owned by: our `root` variable = 1 strong owner.
        // the child points at root only via WEAK, so it does NOT add to strong count.
        assert_eq!(Rc::strong_count(&root), 1);
        assert_eq!(Rc::weak_count(&root), 1); // the one weak link from child

        // child is owned by: our `child` variable + root's children list = 2 strong.
        assert_eq!(Rc::strong_count(&child), 2);
    }
}
```

Run it:

```bash
cargo test -p day04-pointers
cargo clippy -p day04-pointers
```

The `counts_prove_no_cycle` test is the whole point: it shows the root's **strong** count stays at 1 even though a child points back at it. If we'd used `Rc` for the parent link instead of `Weak`, that count would be 2 and nothing would ever free — a leak. You just built a cycle-free two-way tree. That's a genuinely tricky thing in many languages, made safe here.

---

## 8. Stretch Goals (optional, only if you're enjoying it)

- **`root()` method:** walk all the way up the parent links and return the topmost node.
- **`descendant_count()`:** count all nodes below a given node (walk the children recursively).
- **See the leak yourself:** temporarily change the parent link from `Weak` to `Rc`, run `counts_prove_no_cycle`, and watch the counts climb. Then change it back. *Seeing* the leak is the best way to remember why `Weak` exists.

---

## Day 4 — Definition of Done

- [ ] You can say, in one plain sentence each, what `Box`, `Rc`, `Arc`, and `Weak` are for
- [ ] The tree exercise compiles; children find parents and parents list children
- [ ] `depth()` returns correct values by walking up `Weak` links
- [ ] The `counts_prove_no_cycle` test passes — you've proven there's no leak
- [ ] (Bonus) You temporarily swapped `Weak` for `Rc` and *watched* the count leak, then reverted
- [ ] Tests green, clippy clean
- [ ] README "key takeaway" row updated

**Key takeaway in one line:** *`Box` = heap; `Rc`/`Arc` = many owners (single-thread / multi-thread); `Weak` = point without owning, to break cycles.* Tomorrow (Day 5) we learn how to actually **change** shared data with `Cell` and `RefCell` — the `RefCell` you used today as a black box gets fully explained.
