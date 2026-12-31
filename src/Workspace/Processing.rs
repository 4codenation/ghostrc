use std::fs;
use std::io::Write;
use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::CommandLine::Arguments::{Arguments, WriteMode};
use crate::Pipeline::Format::FormatSource;
use crate::Support::Logger;
use crate::Workspace::Difference::Describe;
use crate::Workspace::Discovery::FileTask;
use crate::Workspace::Writer::{Backup, CopyDestination, WriteAtomically, WriteCopy};

pub enum Outcome {
    Formatted { Original: String, Output: String },
    Skipped(String),
    Failed(String),
}

#[derive(Default)]
pub struct Summary {
    pub Files: usize,
    pub Written: usize,
    pub Pending: usize,
    pub Failures: usize,
    pub Languages: Vec<(String, usize)>,
}

impl Summary {
    fn Count(&mut self, Language: &str) {
        self.Files += 1;
        match self.Languages.iter().position(|(Name, _)| Name == Language) {
            Some(Index) => self.Languages[Index].1 += 1,
            None => self.Languages.push((Language.to_string(), 1)),
        }
    }
}

pub fn Emit(Text: &str) -> Result<(), String> {
    let mut Handle = std::io::stdout();
    Handle.write_all(Text.as_bytes()).and_then(|_| Handle.flush()).map_err(|Failure| format!("Cannot Write Output: {Failure}"))
}

fn Process(Task: &FileTask) -> Outcome {
    Logger::Debug(&format!("{} Uses Language {} With Engine {}", Task.Location.display(), Task.Profile.Name, Task.Profile.Text("Engine")));
    let Bytes = match fs::read(&Task.Location) {
        Ok(Bytes) => Bytes,
        Err(Failure) => return Outcome::Failed(format!("Cannot Read File: {Failure}")),
    };
    if Bytes.contains(&0) {
        return Outcome::Skipped("Binary File".to_string());
    }
    let Ok(Original) = String::from_utf8(Bytes) else {
        return Outcome::Skipped("Not Valid UTF-8".to_string())
    };
    match FormatSource(&Original, &Task.Profile, &Task.Settings) {
        Ok(Output) => Outcome::Formatted { Original, Output },
        Err(Failure) => Outcome::Failed(Failure),
    }
}

pub fn ProcessAll(Tasks: &[FileTask], Jobs: usize) -> Vec<Outcome> {
    let Cursor = AtomicUsize::new(0);
    let Collected: Mutex<Vec<(usize, Outcome)>> = Mutex::new(Vec::with_capacity(Tasks.len()));
    let Available = std::thread::available_parallelism().map_or(1, |Count| Count.get());
    let Workers = if Jobs == 0 {
        Available
    } else {
        Jobs
    }.min(Tasks.len());
    std::thread::scope(|Scope| {
        for _ in 0..Workers {
            Scope.spawn(|| loop {
                let Index = Cursor.fetch_add(1, Ordering::Relaxed);
                let Some(Task) = Tasks.get(Index) else {
                    break
                };
                let Finished = std::panic::catch_unwind(AssertUnwindSafe(|| Process(Task))).unwrap_or_else(|_| Outcome::Failed("Internal Formatter Failure".to_string()));
                if let Ok(mut Guard) = Collected.lock() {
                    Guard.push((Index, Finished));
                }
            });
        }
    });
    let mut Results = Collected.into_inner().unwrap_or_else(|Poisoned| Poisoned.into_inner());
    Results.sort_by_key(|(Index, _)| *Index);
    Results.into_iter().map(|(_, Finished)| Finished).collect()
}

pub fn Apply(Parsed: &Arguments, CopyDirectory: &Path, Task: &FileTask, Finished: Outcome, Totals: &mut Summary) -> Result<(), String> {
    let Shown = Task.Location.display();
    Totals.Count(&Task.Profile.Name);
    let (Original, Output) = match Finished {
        Outcome::Formatted { Original, Output } => (Original, Output),
        Outcome::Skipped(Reason) => {
            Logger::Warning(&format!("Skipped {Shown}: {Reason}"));
            return Ok(());
        }
        Outcome::Failed(Reason) => {
            Totals.Failures += 1;
            Logger::Error(&format!("{Shown}: {Reason}"));
            return Ok(());
        }
    };
    let Changed = Original != Output;
    if Parsed.Difference && Changed {
        Emit(&Describe(&Original, &Output, &Shown.to_string()))?;
    }
    let Written = match Parsed.Mode {
        WriteMode::Preview => {
            if !Parsed.Difference {
                Emit(&Output)?;
            }
            return Ok(());
        }
        WriteMode::Check if Changed => {
            Totals.Pending += 1;
            Logger::Warning(&format!("Needs Formatting: {Shown}"));
            return Ok(());
        }
        WriteMode::Overwrite if Changed => {
            let Saved = if Parsed.Backup {
                Backup(&Task.Location)
            } else {
                Ok(())
            };
            Saved.and_then(|_| WriteAtomically(&Task.Location, &Output)).map(|_| format!("Formatted: {Shown}"))
        }
        WriteMode::Duplicate => {
            let Destination = CopyDestination(&Task.Location, CopyDirectory);
            WriteCopy(&Destination, &Output).map(|_| format!("Copied: {Shown} To {}", Destination.display()))
        }
        _ => {
            Logger::Verbose(&format!("Unchanged: {Shown}"));
            return Ok(());
        }
    };
    match Written {
        Ok(Message) => {
            Totals.Written += 1;
            Logger::Information(&Message);
        }
        Err(Failure) => {
            Totals.Failures += 1;
            Logger::Error(&format!("Cannot Write {Shown}: {Failure}"));
        }
    }
    Ok(())
}
