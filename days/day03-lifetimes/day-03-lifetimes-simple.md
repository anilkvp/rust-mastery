# Day 3 — Lifetimes Made Simple (Easy Edition)

**Goal:** Make lifetimes click. Most people find them scary, but the core idea is simple once you see it the right way. By the end you'll know what those `'a` symbols actually mean, why your code usually doesn't need them, and how to hold references into a string without ever copying it. Budget ~1.5–2 hours. Read slowly — this topic rewards patience.

Work in `days/day03-lifetimes`. Clippy-on-save on.

---

## The one idea that makes lifetimes easy

Here's the thing nobody tells you clearly: **a lifetime does not control how long anything lives.** It can't make a value live longer or shorter. It does nothing to your data at all.

So what *is* it? A lifetime is just a **label** that the compiler uses to check one simple thing:

> "Are you trying to use a reference *after* the thing it points to is gone?"

That's the whole job. A reference is like a sticky note with someone's home address on it. If that person moves away (the data is dropped), the address on your sticky note is now useless — and using it would be a bug. Lifetimes are how Rust makes sure you never read from a stale sticky note.

When you write `'a` in your code, you're not *setting* anything. You're just **labeling which references are connected**, so the compiler can follow the connections and catch stale ones. That's it. Keep this picture in your head and everything below makes sense.

---

## 1. Why some functions need a label

Look at this function. It takes two strings and returns whichever is longer:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

The `'a` label is saying something simple: *"the string I return is one of these two inputs, so it lives exactly as long as they do."*

Why does the compiler need to be told this? Because it returns *either* `x` *or* `y`, and it can't know in advance which one. So it has to assume the returned reference is tied to **both** inputs. The label `'a` is how you say "these three references are all connected."

And here's the label doing its job — catching a real bug:

```rust
let answer;
{
    let short = String::from("hi");
    answer = longest("hello there", short.as_str()); // answer might point at `short`
}                                                      // `short` is dropped here!
// println!("{answer}");  // ERROR: `short` does not live long enough
```

The compiler sees that `answer` *might* be pointing at `short`, and `short` just got dropped. So using `answer` afterward could read a stale sticky note. It stops you. **That's the entire point of lifetimes** — and notice, the label didn't change how long anything lived. It just let the compiler connect the dots and spot the danger.

---

## 2. Why you usually don't write labels at all

If lifetimes are everywhere, why is most Rust code free of `'a` symbols? Because the compiler **fills them in automatically** in the obvious cases. This is called *elision* (a fancy word for "leaving things out").

The main rule that covers 90% of cases: **if a function takes one reference and returns a reference, the output obviously borrows from that one input** — so the compiler connects them for you, no label needed.

```rust
fn first_word(s: &str) -> &str {     // no 'a needed!
    s.split_whitespace().next().unwrap_or("")
}
```

Here there's only one input reference (`s`), so the returned `&str` must come from it. The compiler figures that out on its own.

The same applies to methods that return a reference — they almost always borrow from `self`, and the compiler assumes exactly that. So you rarely label methods either.

**The simple rule:** you only write `'a` when the compiler genuinely can't guess the connection — like `longest`, where there are *two* input references and it can't tell which one the output came from. When you see the error *"missing lifetime specifier,"* it's just the compiler saying: *"I can't guess which reference this is connected to — please tell me."* It's a polite request, not a scolding.

---

## 3. When a struct holds a reference

This is the case you'll meet most, and it's exactly what today's exercise needs. If a struct *stores* a reference, it needs a label:

```rust
struct Highlight<'a> {
    text: &'a str,   // this struct is holding a reference to a str it doesn't own
}
```

The `'a` here means: *"a `Highlight` cannot outlive the string it's pointing at."* Makes sense — if the string is gone, the `Highlight` is holding a stale sticky note, so Rust won't let it survive longer.

```rust
let h;
{
    let sentence = String::from("look at this");
    h = Highlight { text: &sentence }; // h borrows from sentence
}                                       // sentence dropped here
// println!("{}", h.text);              // ERROR: sentence doesn't live long enough
```

Why does this matter so much? Because it lets you build **fast parsers that don't copy anything**. Instead of copying little pieces of a string into new `String`s (which allocates memory each time — slow), your parser can hold `&str` slices that point *into* the original string. No copying, and the compiler guarantees you never use a slice after the original is gone. That's today's exercise.

---

## 4. The word `'static` (just two meanings to remember)

You'll bump into `'static`. It has two meanings, and people mix them up. Keep them separate:

**Meaning 1: a reference that's valid for the whole program.** Text you write directly in quotes lives in your program forever, so it's `&'static str`:

```rust
let s: &'static str = "I live forever — I'm baked into the program";
```

**Meaning 2: a type that doesn't borrow anything temporary** (written `T: 'static`). This does NOT mean "lives forever." It means "this thing owns all its data and isn't holding any short-lived sticky notes." An owned `String` qualifies, because it owns its text and points at nothing external.

You'll meet meaning 2 in Week 3, when starting a thread: the thread might outlive the function that started it, so its data can't be borrowed sticky-notes — it must be owned. That's all `T: 'static` is asking for there.

**Quick way to remember:**
- `&'static` = "this reference never goes stale."
- `T: 'static` = "this thing borrows nothing temporary (it owns its stuff)."

If you ever get a `'static` error, the fix is usually *"give it owned data"* (like a `String`), not *"sprinkle `'static` everywhere."*

---

## 5. (Optional) A word you'll hear: variance

You can skip this on a first read. But one term will pop up later, so here's the gentle version:

Most references are happy to be used where a *shorter-lived* reference is expected. A reference that's valid longer can always stand in for one that's needed for a shorter time — that's just common sense (if it's good for a year, it's good for today). That flexibility has a name: **covariance**.

The one exception is `&mut` (mutable references), which are stricter and won't flex like that. That's why mutable references sometimes feel fussier about lifetimes than you'd expect.

You don't need to *do* anything with this today. Just file away the words "covariant" (the easy flexible case) and the fact that `&mut` is the stubborn exception. We'll come back to it in Week 4.

---

## 6. Exercise — A Zero-Copy Tokenizer (the main event, ~50 min)

Let's build something real that uses everything above: a tokenizer that chops a string into words **without copying anything**. Every word it gives you is a slice pointing *into* the original string. This exact technique powers the fastest parsers in Rust.

### Part A — the tokenizer

```rust
// days/day03-lifetimes/src/lib.rs

/// Splits a string into words. Each word it returns is a slice that points
/// INTO the original string — no copying, no new memory.
pub struct Tokenizer<'a> {
    rest: &'a str,   // the part we haven't chopped up yet
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self { rest: input }
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = &'a str;   // each word borrows from the same string the input did

    fn next(&mut self) -> Option<Self::Item> {
        // 1. skip any spaces at the front
        let start = self.rest.find(|c: char| !c.is_whitespace())?;
        let from_word = &self.rest[start..];

        // 2. find where this word ends (next space, or end of string)
        let end = from_word.find(char::is_whitespace).unwrap_or(from_word.len());
        let word = &from_word[..end];

        // 3. move `rest` forward, past the word we just took
        self.rest = &from_word[end..];

        Some(word)
    }
}
```

The label `'a` ties three things together: the input string, the `Tokenizer`, and every word it hands out. They're all connected, so the compiler guarantees you can't keep a word around after the original string is gone.

One nice consequence to notice: the words borrow from the **original string**, not from the `Tokenizer`. So you can collect all the words and keep using them even after the `Tokenizer` itself is thrown away (one of the tests proves this).

### Part B — find the longest word

```rust
/// Returns the longest word in the input (borrowing it, not copying).
pub fn longest_word(input: &str) -> Option<&str> {
    Tokenizer::new(input).max_by_key(|word| word.len())
}
```

Notice: no `'a` labels here! There's only one input reference, so the compiler connects the output to it automatically (the rule from §2). Try adding the labels yourself (`fn longest_word<'a>(input: &'a str) -> Option<&'a str>`) and confirm it means the exact same thing.

### Part C — a struct that remembers the longest word

This is the trickier bit — a struct holding a reference into a string:

```rust
/// Holds a piece of text and remembers its longest word.
/// Both fields share 'a because `longest` points INTO `text`.
pub struct TextStats<'a> {
    text: &'a str,
    longest: Option<&'a str>,
}

impl<'a> TextStats<'a> {
    pub fn new(text: &'a str) -> Self {
        let longest = longest_word(text);
        Self { text, longest }
    }

    pub fn longest(&self) -> Option<&str> {
        self.longest
    }

    pub fn word_count(&self) -> usize {
        Tokenizer::new(self.text).count()
    }
}
```

The `longest` field points into the *same* `text` the struct also holds, so they share the same label `'a`. This is safe because they point at the same string with the same lifetime. A `TextStats` can't outlive the string you gave it — which is exactly what we want.

### Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_into_words() {
        let input = "the quick  brown   fox";
        let words: Vec<&str> = Tokenizer::new(input).collect();
        assert_eq!(words, vec!["the", "quick", "brown", "fox"]);
    }

    #[test]
    fn proves_no_copying_happened() {
        // Each word should be a slice INSIDE the original string.
        // We check that by comparing memory addresses.
        let input = "hello world";
        let words: Vec<&str> = Tokenizer::new(input).collect();

        let start = input.as_ptr() as usize;
        let end = start + input.len();
        for w in &words {
            let addr = w.as_ptr() as usize;
            assert!(addr >= start && addr < end, "word lives inside the original string");
        }
    }

    #[test]
    fn handles_extra_spaces() {
        let input = "   spaced   out   ";
        let words: Vec<&str> = Tokenizer::new(input).collect();
        assert_eq!(words, vec!["spaced", "out"]);
    }

    #[test]
    fn empty_input_gives_no_words() {
        assert_eq!(Tokenizer::new("").count(), 0);
        assert_eq!(Tokenizer::new("    ").count(), 0);
    }

    #[test]
    fn finds_longest_word() {
        assert_eq!(longest_word("a bb cccc dd"), Some("cccc"));
        assert_eq!(longest_word(""), None);
    }

    #[test]
    fn text_stats_works() {
        let text = "ownership and borrowing and lifetimes";
        let stats = TextStats::new(text);
        assert_eq!(stats.longest(), Some("ownership"));
        assert_eq!(stats.word_count(), 5);
    }

    #[test]
    fn words_outlive_the_tokenizer() {
        let input = "still here";
        let words: Vec<&str> = {
            let t = Tokenizer::new(input);
            t.collect()   // the Tokenizer `t` is dropped at the end of this block...
        };
        // ...but the words borrow `input`, not `t`, so they're still valid!
        assert_eq!(words, vec!["still", "here"]);
    }
}
```

Run it:

```bash
cargo test -p day03-lifetimes
cargo clippy -p day03-lifetimes
```

The `proves_no_copying_happened` test is the satisfying one. It checks the memory address of each word and confirms every single one lives *inside* the original string. No copies were made. This is the trick behind serde's fast parsing, the `nom` parser library, and ripgrep's speed — and you just built a tiny version of it.

---

## 7. The error you'll probably hit (and how to read it)

At some point you'll try something like this and get an error:

```rust
fn broken() -> &str {
    let s = String::from("temporary");
    &s                  // returning a reference to `s`...
}                       // ...but `s` is dropped right here!
```

```
error[E0515]: cannot return value referencing local variable `s`
```

This error means: *"You're trying to hand back a sticky note pointing at something that's about to be thrown away."* The `String` `s` was created inside the function, so it dies when the function ends — and the reference would be stale.

**The fix is never "add a lifetime label."** You can't label your way out of this. The fix is to **return owned data instead** — return the `String` itself, not a `&str` pointing into it:

```rust
fn fixed() -> String {
    String::from("temporary")   // hand back the owned thing, no dangling reference
}
```

Learning to recognize *"I'm trying to return a reference to something I made locally"* solves half of all lifetime confusion.

---

## 8. Stretch Goals (optional)

- **Split on something else:** make a version of `Tokenizer` that splits on commas instead of spaces. The lifetime story is exactly the same — good practice that the labels don't change.
- **See the cost of copying:** write a second version of the tokenizer that returns `Vec<String>` (owned copies) instead of `Vec<&str>`. It'll be simpler to write (no lifetimes!) but it allocates memory for every word. Feeling that difference *is* the lesson — zero-copy is faster precisely because it skips all that.
- **Break it on purpose:** write the `broken()` function from §7, read the full error, then fix it. Reading the error slowly is the real skill.

---

## Day 3 — Definition of Done

- [ ] You can explain a lifetime in one sentence: *a label that lets the compiler check you never use a reference after its data is gone*
- [ ] You know why `longest` needs a label but `first_word` doesn't (one input vs two)
- [ ] The tokenizer works, and the address test *proves* no copying happened
- [ ] `TextStats` compiles, holding a reference into its own `text` field
- [ ] You can say the difference between `&'static str` and `T: 'static` in plain words
- [ ] You hit (or triggered) the "returns reference to local" error and fixed it by returning owned data
- [ ] Tests green, clippy clean
- [ ] README "key takeaway" row updated

**Key takeaway in one line:** *A lifetime is just a label that lets the compiler make sure you never use a reference after the thing it points to is gone — it never changes how long anything lives.* You write labels only when the compiler can't guess the connection (a struct holding a reference, or a function that could return one of several). The big payoff is zero-copy parsing: holding `&str` slices into a string instead of copying it. Tomorrow (Day 4) we go to the heap with `Box`, `Rc`, `Arc`, and `Weak` — letting several owners share the same data.
