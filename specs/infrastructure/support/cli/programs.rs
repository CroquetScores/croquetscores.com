//! A program runner that is the scenario's own, for the features that say what a program of the
//! computer would be run with and what is made of its answer: nothing is run, what was asked is
//! kept, and it ends as the scenario said it would. Included by the steps of each such feature.
use std::sync::Mutex;

use async_trait::async_trait;
use croquetscores_infrastructure::database::pg_dump::{Ended, Program, RunProgram};

/// How the program a scenario stands in for ends.
#[derive(Debug, Clone)]
pub enum Ends {
    As(Ended),
    /// There is no such program on the computer.
    NotThere,
}

/// The scenario's own program runner: nothing is run, what was asked is kept, and it ends as the
/// scenario said it would.
#[derive(Debug)]
pub struct ScenarioPrograms {
    pub ends: Mutex<Ends>,
    /// Every program asked for, in the order they were.
    pub asked: Mutex<Vec<Program>>,
}

impl Default for ScenarioPrograms {
    fn default() -> Self {
        Self {
            ends: Mutex::new(Ends::As(Ended {
                code: Some(0),
                said: String::new(),
            })),
            asked: Mutex::new(Vec::new()),
        }
    }
}

impl ScenarioPrograms {
    /// Has the program end in success, saying nothing.
    ///
    /// # Panics
    ///
    /// As `end` does: where a lock on how the program ends has been poisoned by a panic while it
    /// was held.
    pub fn ends_in_success(&self) {
        self.end(Ends::As(Ended {
            code: Some(0),
            said: String::new(),
        }));
    }

    /// Has the program end in failure, saying `said`.
    ///
    /// # Panics
    ///
    /// As `end` does: where a lock on how the program ends has been poisoned by a panic while it
    /// was held.
    pub fn ends_in_failure(&self, said: &str) {
        self.end(Ends::As(Ended {
            code: Some(1),
            said: said.to_owned(),
        }));
    }

    /// Takes the program off the computer, so that asking for it finds nothing there.
    ///
    /// # Panics
    ///
    /// As `end` does: where a lock on how the program ends has been poisoned by a panic while it
    /// was held.
    pub fn is_not_there(&self) {
        self.end(Ends::NotThere);
    }

    /// Has the program end as `ends` says.
    ///
    /// # Panics
    ///
    /// Where a lock on how the program ends has been poisoned by a panic while it was held.
    fn end(&self, ends: Ends) {
        *self.ends.lock().expect("how the program ends") = ends;
    }

    /// The first program that was asked for: the features that ask this have one asked for.
    ///
    /// # Panics
    ///
    /// Where no program was asked for, or where a lock on what was asked has been poisoned by a
    /// panic while it was held.
    pub fn asked(&self) -> Program {
        self.asked
            .lock()
            .expect("what was asked")
            .first()
            .cloned()
            .expect("No program was asked for.")
    }
}

#[async_trait]
impl RunProgram for ScenarioPrograms {
    /// Runs `program`, and answers how it ended.
    ///
    /// # Panics
    ///
    /// Where a lock on what was asked, or on how the program ends, has been poisoned by a panic
    /// while it was held.
    async fn run(&self, program: &Program) -> std::io::Result<Ended> {
        self.asked
            .lock()
            .expect("what was asked")
            .push(program.clone());
        match self.ends.lock().expect("how the program ends").clone() {
            Ends::As(ended) => Ok(ended),
            Ends::NotThere => Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "No such file or directory",
            )),
        }
    }
}

/// The argument after `flag` among `program`'s, where it has one.
pub fn argument_after<'a>(program: &'a Program, flag: &str) -> Option<&'a str> {
    let at = program.args.iter().position(|each| each == flag)?;
    program.args.get(at + 1).map(String::as_str)
}
