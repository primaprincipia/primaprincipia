//! The example of the pipes lesson: `cat app.log | grep <word> | wc -l`.

pub const LOG: [&str; 6] = [
    "08:01 info started",
    "08:02 error no network",
    "08:05 info saved",
    "08:07 error disk full",
    "08:09 error no network",
    "08:12 info stopped",
];

/// By this step, every line has been counted and the result is printed.
pub const LAST: usize = LOG.len() + 3;

/// Where a line is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    File,
    /// Between `cat` and `grep`.
    First,
    /// Between `grep` and `wc`.
    Second,
    /// Just rejected by `grep`.
    Dropped,
    Gone,
    Counted,
}

/// `cat` writes one line per step, and all programs run at the same time.
pub fn place(line: usize, word: &str, step: usize) -> Place {
    match (step.saturating_sub(line), LOG[line].contains(word)) {
        (0, _) => Place::File,
        (1, _) => Place::First,
        (2, true) => Place::Second,
        (2, false) => Place::Dropped,
        (_, true) => Place::Counted,
        (_, false) => Place::Gone,
    }
}

pub fn counted(word: &str, step: usize) -> usize {
    (0..LOG.len())
        .filter(|&i| place(i, word, step) == Place::Counted)
        .count()
}

/// Whether `cat` (0), `grep` (1) or `wc` (2) has ended. Each one ends a step
/// after the one before, when it notices that there is no more input.
pub fn ended(program: usize, step: usize) -> bool {
    step > LOG.len() + program
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assemble::catalog, content::Kind, parse};

    #[test]
    fn does_what_the_text_says() {
        let at = |step| [place(0, "error", step), place(1, "error", step)];
        assert_eq!(at(1), [Place::First, Place::File]);
        assert_eq!(at(2), [Place::Dropped, Place::First]);
        assert_eq!(at(3), [Place::Gone, Place::Second]);
        assert_eq!((counted("error", LAST), ended(2, LAST)), (3, true));
    }

    #[test]
    fn nothing_moves_after_a_program_has_ended() {
        for (program, place_after) in [(0, Place::First), (1, Place::Second)] {
            let step = (0..).find(|&s| ended(program, s)).unwrap();
            assert!((0..LOG.len()).all(|i| place(i, "", step) != place_after || program == 1));
            assert!((0..LOG.len()).all(|i| place(i, "", step + 1) != place_after));
        }
    }

    #[test]
    fn log_is_the_one_in_the_lesson() {
        let module = catalog().module("cs-base-shell");
        let lesson = parse::lesson(module, module.lesson("pipes").unwrap());
        let Kind::Terminal(commands) = &lesson.figures[0].kind else {
            panic!("a terminal")
        };
        assert_eq!(commands[0].output, LOG);
    }
}
