use std::{
    cell::RefCell,
    ops::Deref,
    rc::{Rc, Weak},
};

pub struct Node {
    pub value: i32,
    pub parent: RefCell<Weak<Node>>,
    pub children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    #[must_use]
    pub fn new(value: i32) -> Rc<Node> {
        Rc::new(Node {
            value,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn add_child(parent: &Rc<Node>, child: &Rc<Node>) {
        parent.children.borrow_mut().push(Rc::clone(child));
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

        assert_eq!(root.depth(), 0); // root has no parent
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
