use std::{cell::RefCell, collections::HashMap, sync::LazyLock};

pub struct Memo<F> {
    func: F,
    cache: RefCell<HashMap<u64, u64>>,
}

impl<F: Fn(u64) -> u64> Memo<F> {
    pub fn new(func: F) -> Self {
        Self {
            func,
            cache: RefCell::new(HashMap::new()),
        }
    }

    pub fn get(&self, arg: u64) -> u64 {
        if let Some(&cached) = self.cache.borrow().get(&arg) {
            return cached;
        }

        let result = (self.func)(arg);
        self.cache.borrow_mut().insert(arg, result);
        result
    }

    pub fn cached_count(&self) -> usize {
        self.cache.borrow().len()
    }
}

pub static APP_NAME: LazyLock<String> = LazyLock::new(|| String::from("rust-mastery-app"));

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn computes_once_then_reuses() {
        let calls = Cell::new(0);

        let memo = Memo::new(|x: u64| {
            calls.set(calls.get() + 1); // count how many times we actually compute
            x * x
        });

        assert_eq!(memo.get(5), 25); // computes
        assert_eq!(memo.get(5), 25); // cached — no compute
        assert_eq!(memo.get(5), 25); // cached
        assert_eq!(calls.get(), 1); // PROOF: computed only once for input 5

        assert_eq!(memo.get(6), 36); // new input — computes
        assert_eq!(calls.get(), 2); // now twice total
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

    #[test]
    fn lazy_static_config_works() {
        assert_eq!(&*APP_NAME, "rust-mastery-app");
        assert_eq!(APP_NAME.len(), 16); // touched again — same value, not rebuilt
    }
}
