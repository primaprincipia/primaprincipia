//! The example process of the virtual memory lesson, and a small TLB.

/// Pages of process A and the frames that hold them.
pub const PROCESS_A: [(u32, u32, &str); 5] = [
    (0x00400, 0x47, "code"),
    (0x00401, 0x44, "code"),
    (0x80001, 0x42, "heap"),
    (0x80002, 0x46, "heap"),
    (0xBFFFF, 0x41, "stack"),
];
pub const PROCESS_B: [(u32, u32, &str); 3] = [
    (0x00400, 0x43, "code"),
    (0x80001, 0x45, "heap"),
    (0xBFFFF, 0x48, "stack"),
];

pub fn frame_of(page: u32) -> Option<u32> {
    PROCESS_A.iter().find(|p| p.0 == page).map(|p| p.1)
}

pub const TLB_SIZE: usize = 4;

#[derive(Clone, Default)]
pub struct Tlb {
    /// (page, frame, time of last use)
    pub slots: [Option<(u32, u32, usize)>; TLB_SIZE],
    pub hits: usize,
    pub misses: usize,
    pub last: Option<Access>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Access {
    pub addr: u32,
    pub slot: usize,
    pub hit: bool,
    pub evicted: Option<u32>,
}

impl Tlb {
    pub fn run(trace: impl IntoIterator<Item = u32>) -> Self {
        let mut tlb = Self::default();
        trace.into_iter().for_each(|a| tlb.access(a));
        tlb
    }

    /// Access an address in one of process A's pages.
    fn access(&mut self, addr: u32) {
        let page = addr >> 12;
        let now = self.hits + self.misses + 1;
        let found = self
            .slots
            .iter()
            .position(|s| s.is_some_and(|s| s.0 == page));
        // An empty slot if there is one, otherwise the least recently used.
        let slot = found.unwrap_or_else(|| {
            (0..TLB_SIZE)
                .min_by_key(|&i| self.slots[i].map_or(0, |s| s.2))
                .unwrap()
        });
        let evicted = if found.is_none() {
            self.slots[slot].map(|s| s.0)
        } else {
            None
        };
        if found.is_some() {
            self.hits += 1;
        } else {
            self.misses += 1;
        }
        self.slots[slot] = Some((page, frame_of(page).expect("mapped page"), now));
        self.last = Some(Access {
            addr,
            slot,
            hit: found.is_some(),
            evicted,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figures::TRACE;

    #[test]
    fn no_frame_is_used_twice() {
        let mut frames: Vec<_> = PROCESS_A.iter().chain(&PROCESS_B).map(|p| p.1).collect();
        frames.sort();
        frames.dedup();
        assert_eq!(frames.len(), PROCESS_A.len() + PROCESS_B.len());
    }

    #[test]
    fn trace_does_what_the_text_says() {
        assert!(!Tlb::run(TRACE[..1].iter().copied()).last.unwrap().hit);
        assert!(Tlb::run(TRACE[..2].iter().copied()).last.unwrap().hit);
        let end = Tlb::run(TRACE).last.unwrap();
        assert_eq!((end.addr >> 12, end.evicted), (0x00401, Some(0x80001)));
    }

    #[test]
    fn process_a_needs_three_second_level_tables() {
        let mut tables: Vec<_> = PROCESS_A.iter().map(|p| p.0 >> 10).collect();
        tables.dedup();
        assert_eq!(tables, [0x001, 0x200, 0x2FF]);
    }
}
