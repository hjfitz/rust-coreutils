struct Node<T> {
    val: T,
    next: Option<Box<Node<T>>>,
}

impl<T> Node<T> {
    pub fn new(val: T) -> Self {
        Self { val, next: None }
    }
}

pub struct Stack<T> {
    tail: Option<Box<Node<T>>>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self { tail: None }
    }

    pub fn push(&mut self, val: T) {
        let mut node = Box::new(Node::new(val));
        if self.tail.is_none() {
            self.tail = Some(node);
        } else {
            node.next = self.tail.take();
            self.tail = Some(node);
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        match self.tail.take() {
            None => None,
            Some(old) => {
                self.tail = old.next;
                return Some(old.val);
            }
        }
    }
}
