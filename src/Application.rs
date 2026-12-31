use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::CommandLine::Arguments::{Arguments, Command, WriteMode};
use crate::Configuration::Settings::{Configuration, ConfigurationFileNames, DefaultSettingsText};
use crate::Pipeline::Format::FormatSource;
use crate::Support::Json::JsonValue;
use crate::Support::Logger;
use crate::Workspace::Difference::Describe;
use crate::Workspace::Discovery::{Discover, Filters, Resolver};
use crate::Workspace::Processing::{Apply, Emit, ProcessAll, Summary};
use crate::Workspace::Watch::Watch;

const HelpText: &str = include_str!("../Resources/Help.txt");

pub fn Run(Values: Vec<String>) -> i32 {
    std::panic::set_hook(Box::new(|Details| Logger::Debug(&Details.to_string())));
    let Completion = Arguments::Parse(Values).and_then(|Parsed| {
        Logger::Configure(Parsed.Verbose, Parsed.Debug, Parsed.Quiet);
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
    match Parsed.Command {
        Command::Help => Emit(HelpText).map(|_| 0),
        Command::Version => Emit(&format!("GhostFormatter {}\n", env!("CARGO_PKG_VERSION"))).map(|_| 0),
        Command::ListSupported => ListSupported(Parsed),
        Command::InitializeConfiguration => InitializeConfiguration(Parsed),
        Command::PrintConfiguration => PrintConfiguration(Parsed),
        Command::Format => match &Parsed.StandardInputName {
            Some(Name) => FormatStandardInput(Parsed, Name),
            None => FormatTargets(Parsed),
        },
    }
}

fn InitializeConfiguration(Parsed: &Arguments) -> Result<i32, String> {
    if Parsed.ConfigurationPath.is_none() {
        if let Some(Existing) = ConfigurationFileNames.iter().find(|Name| Path::new(Name).exists()) {
            return Err(format!("{Existing} Already Exists"));
        }
    }
    let Destination = Parsed.ConfigurationPath.clone().unwrap_or_else(|| PathBuf::from(ConfigurationFileNames[1]));
    if Destination.exists() {
        return Err(format!("{} Already Exists", Destination.display()));
    }
    fs::write(&Destination, DefaultSettingsText).map_err(|Failure| format!("Cannot Create {}: {Failure}", Destination.display()))?;
    Logger::Information(&format!("Created {}", Destination.display()));
    Ok(0)
}

fn ListSupported(Parsed: &Arguments) -> Result<i32, String> {
    let Settings = Resolver::New(Parsed).Resolve(Path::new("."))?;
    let Names = Settings.LanguageNames();
    let mut Listing = format!("{} Supported Languages\n\n", Names.len());
    for Name in &Names {
        if let Some(Profile) = Settings.LanguageNamed(Name) {
            let Extensions = Profile.List("Extensions").join(", ");
            Listing.push_str(&format!("{:<18}{:<14}{Extensions}\n", Name, Profile.Text("Engine")));
        }
    }
    Emit(&Listing)?;
    Ok(0)
}

fn PrintConfiguration(Parsed: &Arguments) -> Result<i32, String> {
    let Target = Parsed.PrintTarget.clone().unwrap_or_default();
    let Location = Path::new(&Target);
    let Settings = Resolver::New(Parsed).Resolve(Location.parent().unwrap_or(Path::new(".")))?;
    let Profile = Settings
        .LanguageFor(Location)
        .or_else(|| Settings.ResolveLanguage(&Target).and_then(|Name| Settings.LanguageNamed(&Name)))
        .ok_or_else(|| format!("Unsupported Language Or File: {Target}"))?;
    let mut Listing = format!("Language: {}\n", Profile.Name);
    for (Key, Value) in Profile.Effective() {
        Listing.push_str(&format!("{Key}: {Value}\n"));
    }
    Emit(&Listing)?;
    Ok(0)
}

fn FormatStandardInput(Parsed: &Arguments, Name: &str) -> Result<i32, String> {
    let Location = Path::new(Name);
    let Settings = Resolver::New(Parsed).Resolve(Location.parent().unwrap_or(Path::new(".")))?;
    let Profile = Settings.LanguageFor(Location).ok_or_else(|| format!("Unsupported File: {Name}"))?;
    let mut Input = String::new();
    std::io::stdin().read_to_string(&mut Input).map_err(|Failure| format!("Cannot Read Standard Input: {Failure}"))?;
    let Output = FormatSource(&Input, &Profile, &Settings)?;
    let Changed = Output != Input;
    if Parsed.Difference {
        if Changed {
            Emit(&Describe(&Input, &Output, Name))?;
        }
    } else if Parsed.Mode != WriteMode::Check {
        Emit(&Output)?;
    }
    Ok(i32::from(Parsed.Mode == WriteMode::Check && Changed))
}

fn BuildFilters(Parsed: &Arguments, Settings: &Configuration, CopyDirectory: &Path) -> Result<Filters, String> {
    let mut Languages = Vec::new();
    for Query in &Parsed.Languages {
        let Name = Settings.ResolveLanguage(Query).ok_or_else(|| format!("Unknown Language: {Query}"))?;
        Languages.push(Name);
    }
    let mut Excludes = Parsed.Excludes.clone();
    if Parsed.Mode == WriteMode::Duplicate {
        let Copies = CopyDirectory.to_string_lossy().replace('\\', "/");
        Excludes.push(Copies.trim_start_matches("./").to_string());
    }
    Ok(Filters { Languages, Excludes, Recursive: Parsed.Recursive })
}

fn FormatTargets(Parsed: &Arguments) -> Result<i32, String> {
    if Parsed.Positional.is_empty() && Parsed.TargetFiles.is_empty() && Parsed.TargetDirectories.is_empty() {
        Emit(HelpText)?;
        return Ok(2);
    }
    let mut Source = Resolver::New(Parsed);
    let Settings = Source.Resolve(Path::new("."))?;
    let CopyDirectory = match &Parsed.OutputDirectory {
        Some(Directory) => Directory.clone(),
        None => PathBuf::from(Settings.Setting("CopyDirectory").and_then(JsonValue::AsText).unwrap_or_default()),
    };
    if Parsed.Mode == WriteMode::Duplicate && CopyDirectory.as_os_str().is_empty() {
        return Err("CopyDirectory Must Not Be Empty".to_string());
    }
    let Rules = BuildFilters(Parsed, &Settings, &CopyDirectory)?;
    if Parsed.Watch {
        let Configured = Settings.Setting("WatchIntervalMilliseconds").and_then(JsonValue::AsNumber).map(|Value| Value as u64);
        let Interval = Parsed.Interval.or(Configured).unwrap_or_default();
        return Watch(Parsed, &Rules, &CopyDirectory, Interval);
    }
    let Found = Discover(Parsed, &mut Source, &Rules);
    if Found.Tasks.is_empty() && Found.Failures == 0 {
        Logger::Warning("No Supported Files Found");
    }
    let Outcomes = ProcessAll(&Found.Tasks, Parsed.Jobs);
    let mut Totals = Summary { Failures: Found.Failures, ..Summary::default() };
    for (Task, Finished) in Found.Tasks.iter().zip(Outcomes) {
        Apply(Parsed, &CopyDirectory, Task, Finished, &mut Totals)?;
    }
    if Parsed.Mode != WriteMode::Preview {
        Logger::Information(&format!("Files {}, Written {}, Need Formatting {}, Failed {}", Totals.Files, Totals.Written, Totals.Pending, Totals.Failures));
    }
    if Parsed.Statistics {
        for (Language, Count) in &Totals.Languages {
            Logger::Information(&format!("{Language}: {Count}"));
        }
    }
    Ok(if Totals.Failures > 0 {
        2
    } else if Totals.Pending > 0 {
        1
    } else {
        0
    })
}
