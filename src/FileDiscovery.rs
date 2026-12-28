use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::Configuration::{Configuration, LanguageProfile, Locate};
use crate::Logger;

pub struct Resolver {
    Explicit: Option<PathBuf>,
    Cache: HashMap<Option<PathBuf>, Arc<Configuration>>,
}

impl Resolver {
    pub fn New(Explicit: Option<PathBuf>) -> Resolver {
        Resolver { Explicit, Cache: HashMap::new() }
    }

    pub fn Resolve(&mut self, Directory: &Path) -> Result<Arc<Configuration>, String> {
        let Location = self.Explicit.clone().or_else(|| Locate(Directory));
        if let Some(Found) = self.Cache.get(&Location) {
            return Ok(Arc::clone(Found));
        }
        let Loaded = Arc::new(Configuration::Load(Location.as_deref())?);
        self.Cache.insert(Location, Arc::clone(&Loaded));
        Ok(Loaded)
    }
}

pub struct FileTask {
    pub Location: PathBuf,
    pub Settings: Arc<Configuration>,
    pub Profile: LanguageProfile,
}

pub struct Discovery {
    pub Tasks: Vec<FileTask>,
    pub Failures: usize,
}

impl Discovery {
    fn Walk(&mut self, Directory: &Path, Source: &mut Resolver) -> Result<(), String> {
        let Settings = Source.Resolve(Directory)?;
        let Reading = fs::read_dir(Directory).map_err(|Failure| format!("Cannot Read {}: {Failure}", Directory.display()))?;
        let mut Entries: Vec<fs::DirEntry> = Reading.filter_map(Result::ok).collect();
        Entries.sort_by_key(|Entry| Entry.file_name());
        for Entry in Entries {
            let Ok(Kind) = Entry.file_type() else { continue };
            let Name = Entry.file_name().to_string_lossy().into_owned();
            let Location = Entry.path();
            if Kind.is_dir() {
                if !Settings.IsIgnoredDirectory(&Name) {
                    if let Err(Failure) = self.Walk(&Location, Source) {
                        Logger::Error(&Failure);
                        self.Failures += 1;
                    }
                }
            } else if Kind.is_file() && !Settings.IsIgnoredFile(&Name) {
                if let Some(Profile) = Settings.LanguageFor(&Location) {
                    self.Tasks.push(FileTask { Location, Settings: Arc::clone(&Settings), Profile });
                }
            }
        }
        Ok(())
    }

    fn Single(&mut self, Location: &Path, Source: &mut Resolver) -> Result<(), String> {
        let Settings = Source.Resolve(Location.parent().unwrap_or(Path::new(".")))?;
        match Settings.LanguageFor(Location) {
            Some(Profile) => self.Tasks.push(FileTask { Location: Location.to_path_buf(), Settings: Arc::clone(&Settings), Profile }),
            None => Logger::Warning(&format!("Unsupported File Skipped: {}", Location.display())),
        }
        Ok(())
    }
}

pub fn Discover(Paths: &[PathBuf], Source: &mut Resolver) -> Discovery {
    let mut Found = Discovery { Tasks: Vec::new(), Failures: 0 };
    for Location in Paths {
        let Completion = if Location.is_dir() {
            Found.Walk(Location, Source)
        } else if Location.is_file() {
            Found.Single(Location, Source)
        } else {
            Err(format!("Not Found: {}", Location.display()))
        };
        if let Err(Failure) = Completion {
            Logger::Error(&Failure);
            Found.Failures += 1;
        }
    }
    Found
}
