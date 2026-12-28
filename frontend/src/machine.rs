//! A tiny simulated computer: 16 bytes of memory and a few named variables.
//!
//! Lessons never script animations. They list [`Op`]s, each op produces one or
//! more snapshots of the machine, and the view animates between snapshots.

/// Number of bytes. Addresses fit in one byte, so a pointer is one box too.
pub const SIZE: usize = 16;

#[derive(Clone, Debug, PartialEq)]
pub struct Var {
    pub name: &'static str,
    pub addr: usize,
    pub len: usize,
    pub pointer: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Machine {
    pub mem: [u8; SIZE],
    pub vars: Vec<Var>,
    /// The box being looked at right now.
    pub cursor: Option<usize>,
    pub output: String,
    /// Set when the program touched an address that does not exist.
    pub fault: Option<u8>,
}

#[derive(Clone, Debug)]
pub enum Op {
    Declare {
        name: &'static str,
        addr: usize,
        bytes: &'static [u8],
        pointer: bool,
    },
    Store {
        addr: usize,
        value: u8,
    },
    /// `*p`, where `ptr` is the address of the pointer itself.
    LoadVia {
        ptr: usize,
    },
    /// `*p = value`
    StoreVia {
        ptr: usize,
        value: u8,
    },
    /// `puts(p)`: print characters until a zero byte.
    Puts {
        ptr: usize,
    },
}

impl Machine {
    /// Same memory, with nothing going on.
    pub fn at_rest(&self) -> Machine {
        Machine {
            cursor: None,
            output: String::new(),
            fault: None,
            ..self.clone()
        }
    }

    /// Run one op and return every snapshot along the way (always at least one).
    pub fn run(&self, op: &Op) -> Vec<Machine> {
        let mut m = self.at_rest();
        let mut frames = Vec::new();

        match *op {
            Op::Declare {
                name,
                addr,
                bytes,
                pointer,
            } => {
                m.mem[addr..addr + bytes.len()].copy_from_slice(bytes);
                m.vars.push(Var {
                    name,
                    addr,
                    len: bytes.len(),
                    pointer,
                });
            }
            Op::Store { addr, value } => m.mem[addr] = value,
            Op::LoadVia { ptr } | Op::StoreVia { ptr, .. } => {
                m.cursor = Some(ptr);
                frames.push(m.clone());
                let target = m.mem[ptr];
                if m.look_at(target)
                    && let Op::StoreVia { value, .. } = *op
                {
                    frames.push(m.clone());
                    m.mem[target as usize] = value;
                }
            }
            Op::Puts { ptr } => {
                m.cursor = Some(ptr);
                frames.push(m.clone());
                let mut addr = m.mem[ptr];
                while m.look_at(addr) && m.mem[addr as usize] != 0 {
                    m.output.push(glyph(m.mem[addr as usize]).unwrap_or('�'));
                    frames.push(m.clone());
                    addr += 1;
                }
            }
        }
        frames.push(m);
        frames
    }

    /// Move the cursor, or record a fault if there is no such box.
    fn look_at(&mut self, addr: u8) -> bool {
        let ok = (addr as usize) < SIZE;
        if ok {
            self.cursor = Some(addr as usize);
        } else {
            self.cursor = None;
            self.fault = Some(addr);
        }
        ok
    }
}

/// The printable character for a byte, if it has one.
pub fn glyph(byte: u8) -> Option<char> {
    (byte.is_ascii_graphic() || byte == b' ').then_some(byte as char)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_string(bytes: &[u8]) -> Machine {
        let mut m = Machine::default();
        m.mem[4..4 + bytes.len()].copy_from_slice(bytes);
        m.mem[13] = 4;
        m
    }

    #[test]
    fn puts_stops_at_zero() {
        let frames = with_string(b"Hi!\0no").run(&Op::Puts { ptr: 13 });
        let end = frames.last().unwrap();
        assert_eq!(end.output, "Hi!");
        assert_eq!(end.cursor, Some(7));
        assert_eq!(end.fault, None);
    }

    #[test]
    fn puts_faults_when_it_leaves_memory() {
        let mut m = with_string(b"");
        m.mem[4..].fill(b'a');
        m.mem[13] = 14;
        let end = m.run(&Op::Puts { ptr: 13 }).pop().unwrap();
        assert_eq!(end.output, "aa");
        assert_eq!(end.fault, Some(16));
    }

    #[test]
    fn store_through_pointer_changes_target() {
        let end = with_string(b"H")
            .run(&Op::StoreVia { ptr: 13, value: 74 })
            .pop()
            .unwrap();
        assert_eq!(end.mem[4], 74);
        assert_eq!(end.mem[13], 4);
    }

    #[test]
    fn store_through_bad_pointer_changes_nothing() {
        let mut m = Machine::default();
        m.mem[13] = 200;
        let end = m.run(&Op::StoreVia { ptr: 13, value: 1 }).pop().unwrap();
        assert_eq!(end.mem, m.mem);
        assert_eq!(end.fault, Some(200));
    }
}
