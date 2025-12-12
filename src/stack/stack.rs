pub struct Node<T> {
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
    length: usize,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self {
            tail: None,
            length: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        match &self.tail {
            None => true,
            _ => false,
        }
    }

    pub fn last(&self) -> Option<&T> {
        let mut cursor = &self.tail;
        let mut val = None;
        while let Some(node) = cursor {
            val = Some(&node.val);
            cursor = &node.next;
        }

        val
    }

    pub fn count(&self, target: &T) -> usize
    where
        T: PartialEq,
    {
        let mut total = 0;
        let mut cursor = &self.tail;
        while let Some(node) = cursor {
            if node.val == *target {
                total += 1;
            }
            cursor = &node.next;
        }
        total
    }

    pub fn contains(&self, target: &T) -> bool
    where
        T: PartialEq,
    {
        let mut cursor = &self.tail;
        while let Some(node) = cursor {
            if &node.val == target {
                return true;
            }
            cursor = &node.next;
        }
        false
    }

    pub fn peek(&self) -> Option<&T> {
        match &self.tail {
            None => None,
            Some(node) => Some(&node.val),
        }
    }

    pub fn len(&self) -> usize {
        self.length
    }

    pub fn len_slow(&self) -> usize {
        let mut len = 0;
        let mut cursor = &self.tail;
        while let Some(node) = cursor {
            cursor = &node.next;
            len += 1;
        }
        len
    }

    pub fn push(&mut self, val: T) {
        let mut node = Box::new(Node::new(val));
        node.next = self.tail.take();
        self.tail = Some(node);
        self.length += 1
    }

    pub fn pop(&mut self) -> Option<T> {
        match self.tail.take() {
            None => None,
            Some(old) => {
                self.tail = old.next;
                self.length -= 1;
                return Some(old.val);
            }
        }
    }
}
