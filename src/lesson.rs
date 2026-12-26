//! The "What is a pointer?" lesson: text plus the ops each step performs.
//! Hardcoded for now; this is the part that would later come from Markdown.

use crate::machine::{Machine, Op};

pub const P: usize = 13;
pub const GOAL: &str = "Hi";

pub struct Step {
    pub title: &'static str,
    /// Paragraphs. `backticks` mark code.
    pub text: &'static [&'static str],
    pub code: Option<&'static str>,
    pub ops: &'static [Op],
    /// Learners can change memory themselves on this step.
    pub playground: bool,
}

const STEP: Step = Step { title: "", text: &[], code: None, ops: &[], playground: false };

pub const STEPS: &[Step] = &[
    Step {
        title: "Memory is a row of boxes",
        text: &[
            "Every box holds one byte: a number from 0 to 255. Every box also has its own number, called its address, printed at the top of the card.",
            "This computer has 16 boxes. Yours has billions, but they work the same way.",
        ],
        ..STEP
    },
    Step {
        title: "A variable is a box with a name",
        text: &[
            "When you make a variable, a box gets reserved for it. Here `x` got box 1, and the number 72 went inside.",
            "The name is only for us. The computer just remembers “box 1”.",
        ],
        code: Some("char x = 72;"),
        ops: &[Op::Declare { name: "x", addr: 1, bytes: &[72], pointer: false }],
        ..STEP
    },
    Step {
        title: "A pointer is a box that holds an address",
        text: &[
            "`p` is a variable like any other, so it gets a box too: box 13. What's special is how we use the number inside. It's the address of another box.",
            "`&x` means “the address of x”. That's 1, so 1 is what goes into `p`. The arrow is just a drawing of that number.",
        ],
        code: Some("char *p = &x;"),
        ops: &[Op::Declare { name: "p", addr: P, bytes: &[1], pointer: true }],
        ..STEP
    },
    Step {
        title: "Follow the arrow to read",
        text: &[
            "`*p` means “go to the box that p points at”. It takes two looks: first into `p` to find the address, then into the box at that address.",
        ],
        code: Some("char y = *p;   // y is 72"),
        ops: &[Op::LoadVia { ptr: P }],
        ..STEP
    },
    Step {
        title: "Follow the arrow to write",
        text: &[
            "It works for writing too. We never mention `x` here, but `x` changes, because `p` points at its box.",
            "The number inside `p` stays the same. Only the box at the other end changes.",
        ],
        code: Some("*p = 74;"),
        ops: &[Op::StoreVia { ptr: P, value: 74 }],
        ..STEP
    },
    Step {
        title: "Text is numbers in a row",
        text: &[
            "Memory can't store letters, so each letter gets a number: `H` is 72, `i` is 105. The small character on each card shows which letter its number stands for.",
            "There's an extra 0 at the end. That's how C marks where the text stops.",
        ],
        code: Some("char s[] = \"Hi!\";"),
        ops: &[Op::Declare { name: "s", addr: 4, bytes: b"Hi!\0", pointer: false }],
        ..STEP
    },
    Step {
        title: "Printing walks until it finds a 0",
        text: &[
            "To print text, you hand over the address of the first letter. Nobody says how long the text is.",
            "So `puts` prints one box, moves to the next, and keeps going until it sees a 0.",
        ],
        code: Some("p = s;\nputs(p);"),
        ops: &[Op::Store { addr: P, value: 4 }, Op::Puts { ptr: P }],
        ..STEP
    },
    Step {
        title: "What if the 0 is gone?",
        text: &[
            "Say there's a secret `pin` right after our text, and a bug overwrites the 0 with a question mark.",
            "`puts` can't tell that the text was meant to end, so it walks straight into the pin and prints that as well. Real programs have leaked secrets through bugs like this.",
        ],
        code: Some("char pin[] = \"42\";\ns[3] = '?';\nputs(p);"),
        ops: &[
            Op::Declare { name: "pin", addr: 8, bytes: b"42\0", pointer: false },
            Op::Store { addr: 7, value: b'?' },
            Op::Puts { ptr: P },
        ],
        ..STEP
    },
    Step {
        title: "Your turn",
        text: &[
            "Select a card to change its number or to point `p` at it, then print. You can't break anything, so try odd things. What if `p` points at itself?",
            "A challenge: change one box so that it prints exactly `Hi`.",
        ],
        playground: true,
        ..STEP
    },
];

/// Every snapshot of every step. Each step continues from the previous one.
pub fn timeline() -> Vec<Vec<Machine>> {
    let mut m = Machine::default();
    STEPS
        .iter()
        .map(|step| {
            let mut frames: Vec<_> = Vec::new();
            for op in step.ops {
                frames.extend(m.run(op));
                m = frames.last().unwrap().clone();
            }
            if frames.is_empty() {
                // Nothing happens: same memory, but drop the last step's cursor and output.
                m.cursor = None;
                m.output.clear();
                frames.push(m.clone());
            }
            frames
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(step: usize) -> Machine {
        timeline()[step].last().unwrap().clone()
    }

    #[test]
    fn steps_do_what_the_text_says() {
        assert_eq!(end(3).cursor, Some(1));
        assert_eq!(end(4).mem[1], 74);
        assert_eq!(end(6).output, "Hi!");
        assert_eq!(end(7).output, "Hi!?42");
    }

    #[test]
    fn challenge_is_solvable_with_one_change() {
        let mut m = end(8);
        assert_ne!(m.run(&Op::Puts { ptr: P }).pop().unwrap().output, GOAL);
        m.mem[6] = 0;
        assert_eq!(m.run(&Op::Puts { ptr: P }).pop().unwrap().output, GOAL);
    }
}
