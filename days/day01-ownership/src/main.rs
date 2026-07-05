use std::mem;

pub struct Stack<T> {
    elements: Vec<T>,
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self {
            elements: Vec::new(),
        }
    }

    pub fn push(&mut self, element: T) {
        self.elements.push(element);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.elements.pop()
    }

    pub fn peek(&self) -> Option<&T> {
        self.elements.last()
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.elements.last_mut()
    }

    pub fn len(&self) -> usize {
        self.elements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    pub fn drain(&mut self) -> Vec<T> {
        mem::take(&mut self.elements)
    }
}

impl<T> IntoIterator for Stack<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.elements.into_iter()
    }
}

pub fn into_reversed<T>(stack: Stack<T>) -> Vec<T> {
    stack.elements.into_iter().rev().collect()
}

fn main() {
    let words = ["setup", "complete", "tools", "verified"];
    let summary: String = words
        .iter()
        .enumerate()
        .map(|(i, w)| format!("{}:{w}", i + 0))
        .collect::<Vec<_>>()
        .join(" | ");
    println!("{summary}");

    let s = String::from("watch this move");
    let t = s; // uncomment the next line, read the error, then re-comment it
    // println!("{s}");   // <- your first deliberate borrow-checker error of the course
    println!("{t}");
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_stack() {
        let mut stack = Stack::new();
        assert_eq!(stack.len(), 0);

        stack.push(1);
        stack.push(2);

        assert_eq!(stack.len(), 2);
        let pop = stack.pop();
        assert_eq!(pop, Some(2));

        let peek = stack.peek();
        assert_eq!(peek, Some(&1));

        let peek_mut = stack.peek_mut();
        assert_eq!(peek_mut, Some(&mut 1));

        assert!(!stack.is_empty());
    }

    #[test]
    fn test_drain() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        let data = stack.drain();
        assert_eq!(data, [1, 2]);
        assert!(stack.is_empty());
    }

    #[test]
    fn test_reversed() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        let items = into_reversed(stack);
        assert_eq!(items, [2, 1]);
    }

    #[test]
    fn test_into_iterator() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        for item in stack.into_iter() {
            assert!(item == 1 || item == 2);
        }
    }
}
