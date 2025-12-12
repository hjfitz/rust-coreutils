use crate::stack::Stack;

pub struct TwoStackQueue<T> {
    stack_in: Stack<T>,
    stack_out: Stack<T>,
}

impl<T> TwoStackQueue<T> {
    pub fn new() -> Self {
        Self {
            stack_in: Stack::new(),
            stack_out: Stack::new(),
        }
    }

    pub fn enqueue(&mut self, val: T) {
        self.stack_in.push(val);
    }

    fn pour(&mut self) {
        while let Some(val) = self.stack_in.pop() {
            self.stack_out.push(val);
        }
    }

    pub fn dequeue(&mut self) -> Option<T> {
        if self.stack_in.is_empty() && self.stack_out.is_empty() {
            return None;
        }

        if !self.stack_out.is_empty() {
            self.pour();
        }
        self.stack_out.pop()
    }

    pub fn len(&self) -> usize {
        self.stack_in.len() + self.stack_out.len()
    }

    //pub fn peek_left(&self) -> Option<T> {}

    //pub fn peek_right(&self) -> Option<T> {}
}
