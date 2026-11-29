
struct MinStack {
    items: Vec<i32>,
    mins: Vec<i32>,
}

impl MinStack {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            mins: Vec::new(),
        }
    }

    pub fn push(&mut self, val: i32) {
        self.items.push(val);

        let min = match self.mins.last() {
            Some(&current_min) => current_min.min(val),
            None => val,
        };

        self.mins.push(min);
    }

    pub fn pop(&mut self) {
        self.items.pop();
        self.mins.pop();
    }

    pub fn top(&self) -> i32 {
        *self.items.last().unwrap()
    }

    pub fn get_min(&self) -> i32 {
        *self.mins.last().unwrap()
    }
}
