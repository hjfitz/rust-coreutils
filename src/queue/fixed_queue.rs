use crate::queue::Queue;

pub struct FixedQueue<T> {
    queue: Queue<T>,
    max_len: usize,
    size: usize,
}

impl<T> FixedQueue<T> {
    pub fn new(max_len: usize) -> Self {
        FixedQueue {
            queue: Queue::new(),
            size: 0,
            max_len,
        }
    }

    pub fn enqueue(&mut self, val: T) {
        if self.size == self.max_len {
            self.queue.dequeue();
            self.queue.enqueue(val);
        } else {
            self.queue.enqueue(val);
            self.size += 1;
        }
    }

    pub fn dequeue(&mut self) -> Option<T> {
        match self.size {
            0 => None,
            _ => {
                self.size -= 1;
                self.queue.dequeue()
            }
        }
    }
}
