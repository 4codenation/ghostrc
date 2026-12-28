use std::fs;
use std::io::{Read, Write};
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::CommandLine::{Action, Arguments};
use crate::Configuration::{ConfigurationFileNames, DefaultConfigurationText};
use crate::FileDiscovery::{Discover, FileTask, Resolver};
use crate::Formatter::FormatSource;
use crate::Logger;

const HelpText: &str = include_str!("../Resources/Help.txt");

enum Outcome {
    Formatted { Output: String, Changed: bool },
    Skipped(String),
    Failed(String),
}

pub fn Run(Values: Vec<String>) -> i32 {
    std::panic::set_hook(Box::new(|Details| Logger::Debug(&Details.to_string())));
    let Completion = Arguments::Parse(Values).and_then(|Parsed| {
        Logger::Configure(Parsed.Verbose, Parsed.Debug);
        Execute(&Parsed)
    });
    match Completion {
        Ok(Code) => Code,
        Err(Failure) => {
            Logger::Error(&Failure);
            2
        }
    }
}

fn Execute(Parsed: &Arguments) -> Result<i32, String> {
    match Parsed.Action {
        Action::Help => Emit(HelpText).map(|_| 0),
        Action::Version => Emit(&format!("GhostFormatter {}\n", env!("CARGO_PKG_VERSION"))).map(|_| 0),
        Action::Initialize => Initialize(),
        Action::ListLanguages => ListLanguages(Parsed),
        Action::Format => match &Parsed.StandardInputName {
            Some(Name) => FormatStandardInput(Parsed, Name),
            None => FormatPaths(Parsed),
        },
    }
}

fn Emit(Text: &str) -> Result<(), String> {
    let mut Handle = std::io::stdout();
    Handle.write_all(Text.as_bytes()).and_then(|_| Handle.flush()).map_err(|Failure| format!("Cannot Write Output: {Failure}"))
}

fn Initialize() -> Result<i32, String> {
    if let Some(Existing) = ConfigurationFileNames.iter().find(|Name| Path::new(Name).exists()) {
        return Err(format!("{Existing} Already Exists"));
    }
    fs::write(".ghostrc.json", DefaultConfigurationText).map_err(|Failure| format!("Cannot Create .ghostrc.json: {Failure}"))?;
    Logger::Information("Created .ghostrc.json");
    Ok(0)
}

fn ListLanguages(Parsed: &Arguments) -> Result<i32, String> {
    let mut Source = Resolver::New(Parsed.ConfigurationPath.clone());
    let Settings = Source.Resolve(Path::new("."))?;
    let mut Listing = String::new();
    for Name in Settings.LanguageNames() {
        if let Some(Profile) = Settings.LanguageNamed(&Name) {
            Listing.push_str(&format!("{:<18}{:<14}{}\n", Name, Profile.Text("Engine"), Profile.List("Extensions").join(", ")));
        }
    }
    Emit(&Listing)?;
    Ok(0)
}

fn FormatStandardInput(Parsed: &Arguments, Name: &str) -> Result<i32, String> {
    let Location = Path::new(Name);
    let mut Source = Resolver::New(Parsed.ConfigurationPath.clone());
    let Settings = Source.Resolve(Location.parent().unwrap_or(Path::new(".")))?;
    let Profile = Settings.LanguageFor(Location).ok_or_else(|| format!("Unsupported File: {Name}"))?;
    let mut Input = String::new();
    std::io::stdin().read_to_string(&mut Input).map_err(|Failure| format!("Cannot Read Standard Input: {Failure}"))?;
    let Output = FormatSource(&Input, &Profile, &Settings)?;
    if Parsed.Check {
        return Ok(i32::from(Output != Input));
    }
    Emit(&Output)?;
    Ok(0)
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
    let Ok(Source) = String::from_utf8(Bytes) else { return Outcome::Skipped("Not Valid UTF-8".to_string()) };
    match FormatSource(&Source, &Task.Profile, &Task.Settings) {
        Ok(Output) => {
            let Changed = Output != Source;
            Outcome::Formatted { Output, Changed }
        }
        Err(Failure) => Outcome::Failed(Failure),
    }
}

fn ProcessAll(Tasks: &[FileTask]) -> Vec<Outcome> {
    let Cursor = AtomicUsize::new(0);
    let Collected: Mutex<Vec<(usize, Outcome)>> = Mutex::new(Vec::with_capacity(Tasks.len()));
    let Workers = std::thread::available_parallelism().map_or(1, |Count| Count.get()).min(Tasks.len());
    std::thread::scope(|Scope| {
        for _ in 0..Workers {
            Scope.spawn(|| loop {
                let Index = Cursor.fetch_add(1, Ordering::Relaxed);
                let Some(Task) = Tasks.get(Index) else { break };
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

fn WriteAtomically(Location: &Path, Content: &str) -> std::io::Result<()> {
    let Target: PathBuf = fs::canonicalize(Location)?;
    let mut Name = Target.file_name().map(|Value| Value.to_os_string()).unwrap_or_default();
    Name.push(".GhostFormatterTemporary");
    let Temporary = Target.with_file_name(Name);
    let Permissions = fs::metadata(&Target)?.permissions();
    let Replaced = fs::write(&Temporary, Content)
        .and_then(|_| fs::set_permissions(&Temporary, Permissions))
        .and_then(|_| fs::rename(&Temporary, &Target));
    if Replaced.is_err() {
        fs::remove_file(&Temporary).ok();
    }
    Replaced
}

fn FormatPaths(Parsed: &Arguments) -> Result<i32, String> {
    if Parsed.Paths.is_empty() {
        Emit(HelpText)?;
        return Ok(2);
    }
    let mut Source = Resolver::New(Parsed.ConfigurationPath.clone());
    let Found = Discover(&Parsed.Paths, &mut Source);
    let Outcomes = ProcessAll(&Found.Tasks);
    let mut Failures = Found.Failures;
    let mut Pending = 0usize;
    let mut Written = 0usize;
    for (Task, Finished) in Found.Tasks.iter().zip(Outcomes) {
        let Shown = Task.Location.display();
        match Finished {
            Outcome::Formatted { Output, Changed } => {
                if !Parsed.Write && !Parsed.Check {
                    Emit(&Output)?;
                } else if !Changed {
                    Logger::Verbose(&format!("Unchanged: {Shown}"));
                } else if Parsed.Check {
                    Pending += 1;
                    Logger::Warning(&format!("Needs Formatting: {Shown}"));
                } else {
                    match WriteAtomically(&Task.Location, &Output) {
                        Ok(()) => {
                            Written += 1;
                            Logger::Information(&format!("Formatted: {Shown}"));
                        }
                        Err(Failure) => {
                            Failures += 1;
                            Logger::Error(&format!("Cannot Write {Shown}: {Failure}"));
                        }
                    }
                }
            }
            Outcome::Skipped(Reason) => Logger::Warning(&format!("Skipped {Shown}: {Reason}")),
            Outcome::Failed(Reason) => {
                Failures += 1;
                Logger::Error(&format!("{Shown}: {Reason}"));
            }
        }
    }
    if Parsed.Write || Parsed.Check {
        Logger::Information(&format!("Files {}, Formatted {Written}, Need Formatting {Pending}, Failed {Failures}", Found.Tasks.len()));
    }
    Ok(if Failures > 0 {
        2
    } else if Pending > 0 {
        1
    } else {
        0
    })
}
