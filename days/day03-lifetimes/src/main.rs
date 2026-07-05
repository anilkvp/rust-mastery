pub struct Tokenizer<'a> {
    rest: &'a str, // the unparsed tail; shrinks as we yield tokens
}

impl<'a> Tokenizer<'a> {
    #[must_use]
    pub fn new(input: &'a str) -> Self {
        Self { rest: input }
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = &'a str; // each token borrows from the SAME 'a as the input

    fn next(&mut self) -> Option<Self::Item> {
        let start = self.rest.find(|c: char| !c.is_whitespace())?;

        let from_word = &self.rest[start..];

        let end = from_word
            .find(char::is_whitespace)
            .unwrap_or(from_word.len());

        let word = &from_word[..end];

        self.rest = &from_word[end..];
        Some(word)
    }
}

#[must_use]
pub fn longest_word(input: &str) -> Option<&str> {
    Tokenizer::new(input).max_by_key(|word| word.len())
}

pub struct TextStat<'a> {
    pub rest: &'a str,
    pub longest: Option<&'a str>,
}

impl<'a> TextStat<'a> {
    fn new(input: &'a str) -> Self {
        let longest = longest_word(input);
        Self {
            rest: input,
            longest,
        }
    }

    fn longest(&self) -> Option<&str> {
        self.longest
    }

    fn word_count(&self) -> usize {
        Tokenizer::new(self.rest).count()
    }
}

fn main() {
    let input = "hello world, this is a test";

    // let k = input.find(char::is_whitespace).unwrap_or(input.len());
    //
    // println!("{k}");
    //
    let tokenizer = Tokenizer::new(input);
    for k in tokenizer {
        println!("{:?}", k);
    }

    let longest = longest_word(input).unwrap();
    println!("{longest}");

    let stats = TextStat::new(input);
    let longest = stats.longest().unwrap();
    println!("{longest}");

    let count = stats.word_count();
    println!("{count}");
}
