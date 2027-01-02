use crate::pbc::Fault;

pub const DATA_STACK_CAPACITY: usize = 64;
pub const CALL_STACK_CAPACITY: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataStack {
    values: [i64; DATA_STACK_CAPACITY],
    len: usize,
}

impl DataStack {
    pub const fn new() -> Self {
        Self {
            values: [0; DATA_STACK_CAPACITY],
            len: 0,
        }
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub(crate) fn peek_from_top(&self, depth: usize) -> Result<i64, Fault> {
        if depth >= self.len {
            return Err(Fault::StackUnderflow);
        }

        Ok(self.values[self.len - 1 - depth])
    }

    pub(crate) fn ensure_push_capacity(&self, additional: usize) -> Result<(), Fault> {
        if additional > DATA_STACK_CAPACITY - self.len {
            return Err(Fault::StackOverflow);
        }

        Ok(())
    }

    pub fn push(&mut self, value: i64) -> Result<(), Fault> {
        if self.len == DATA_STACK_CAPACITY {
            return Err(Fault::StackOverflow);
        }

        self.values[self.len] = value;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Result<i64, Fault> {
        if self.len == 0 {
            return Err(Fault::StackUnderflow);
        }

        self.len -= 1;
        Ok(self.values[self.len])
    }
}

impl Default for DataStack {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallStack {
    return_addresses: [usize; CALL_STACK_CAPACITY],
    len: usize,
}

impl CallStack {
    pub const fn new() -> Self {
        Self {
            return_addresses: [0; CALL_STACK_CAPACITY],
            len: 0,
        }
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn push(&mut self, address: usize) -> Result<(), Fault> {
        if self.len == CALL_STACK_CAPACITY {
            return Err(Fault::CallStackOverflow);
        }

        self.return_addresses[self.len] = address;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Result<usize, Fault> {
        if self.len == 0 {
            return Err(Fault::CallStackUnderflow);
        }

        self.len -= 1;
        Ok(self.return_addresses[self.len])
    }
}

impl Default for CallStack {
    fn default() -> Self {
        Self::new()
    }
}
