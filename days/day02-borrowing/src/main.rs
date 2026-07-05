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
    pub books: Vec<Book>,
}

impl Library {
    pub fn add(&mut self, book: Book) {
        self.books.push(book);
    }

    #[must_use]
    pub fn find_by_author(&self, author: &str) -> Vec<&Book> {
        self.books.iter().filter(|b| b.author == author).collect()
    }

    /// Checkout a book
    ///
    /// * `id`: Id of the book to checkout
    /// # Errors
    ///
    /// Returns a `String` error message if the system is busy or
    pub fn checkout(&mut self, id: u32) -> Result<(), String> {
        let book = self.books.iter_mut().find(|b| b.id == id);
        if let Some(book) = book {
            if book.checked_out {
                return Err("Book is already checked out".into());
            }
            book.checked_out = true;
            book.times_borrowed += 1;
            Ok(())
        } else {
            Err("Book not found".into())
        }
    }

    /// Return a book
    ///
    /// * `id`: Book id
    /// # Errors
    ///
    /// Returns a `String` error message if the book is not found
    pub fn return_book(&mut self, id: u32) -> Result<(), String> {
        let book = self.books.iter_mut().find(|b| b.id == id);
        if let Some(book) = book {
            if book.checked_out {
                return Err("Book is already checked out".into());
            }
            book.checked_out = false;
            book.times_borrowed -= 1;
            Ok(())
        } else {
            Err("Book not found".into())
        }
    }

    pub fn copy_author_from_to(&mut self, src_id: u32, dst_id: u32) {
        let src_i = self.books.iter().position(|b| b.id == src_id);
        let dst_i = self.books.iter().position(|b| b.id == dst_id);
        if let (Some(i), Some(j)) = (src_i, dst_i) {
            let author = self.books[i].author.clone(); // borrow of [i] ends on this line
            self.books[j].author = author; // independent borrow of [j]
        }
    }

    pub fn copy_author_from_to_mut(&mut self, src_id: u32, dst_id: u32) {
        unimplemented!()
    }
}

fn main() {
    println!("Hello, world!");
}
#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Library {
        let mut lib = Library::default();
        lib.add(Book {
            id: 1,
            title: "Rust Book".into(),
            author: "Klabnik".into(),
            checked_out: false,
            times_borrowed: 0,
        });
        lib.add(Book {
            id: 2,
            title: "Rustaceans".into(),
            author: "Gjengset".into(),
            checked_out: false,
            times_borrowed: 0,
        });
        lib.add(Book {
            id: 3,
            title: "TRPL 2".into(),
            author: "Klabnik".into(),
            checked_out: false,
            times_borrowed: 0,
        });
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
