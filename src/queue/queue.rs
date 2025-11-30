pub struct Node<T> {
    pub val: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T> Node<T> {
    pub fn new(val: T) -> Self {
        Node { val, next: None }
    }
}

pub struct Queue<T> {
    pub head: Option<Box<Node<T>>>,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Self { head: None }
    }

    pub fn enqueue(&mut self, val: T) {
        let node = Box::new(Node::new(val));
        if self.head.is_none() {
            self.head = Some(node);
        } else {
            let mut cursor = &mut self.head;
            while let Some(cur_node) = cursor {
                if cur_node.next.is_none() {
                    cur_node.next = Some(node);
                    break;
                } else {
                    cursor = &mut cur_node.next;
                }
            }
        }
    }

    pub fn dequeue(&mut self) -> Option<T> {
        let head = &mut self.head;
        match head.take() {
            None => None,
            Some(node) => {
                self.head = node.next;
                return Some(node.val);
            }
        }
    }
}
