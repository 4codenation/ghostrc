use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::CommandLine::Arguments::Arguments;
use crate::Configuration::Profile::LanguageProfile;
use crate::Configuration::Settings::{Configuration, Locate};
use crate::Support::Logger;
use crate::Support::Text::MatchesGlob;

pub struct Resolver {
    Explicit: Option<PathBuf>,
    UseFiles: bool,
    Overrides: Vec<(String, String)>,
    Cache: HashMap<Option<PathBuf>, Arc<Configuration>>,
}

impl Resolver {
    pub fn New(Parsed: &Arguments) -> Resolver {
        Resolver {
            Explicit: Parsed.ConfigurationPath.clone(),
            UseFiles: Parsed.UseConfiguration,
            Overrides: Parsed.Overrides.clone(),
            Cache: HashMap::new(),
        }
    }

    pub fn Resolve(&mut self, Directory: &Path) -> Result<Arc<Configuration>, String> {
        let Location = if self.UseFiles {
            self.Explicit.clone().or_else(|| Locate(Directory))
        } else {
            None
        };
        if let Some(Found) = self.Cache.get(&Location) {
            return Ok(Arc::clone(Found));
        }
        let Loaded = Arc::new(Configuration::Load(Location.as_deref(), &self.Overrides)?);
        self.Cache.insert(Location, Arc::clone(&Loaded));
        Ok(Loaded)
    }
}

pub struct FileTask {
    pub Location: PathBuf,
    pub Settings: Arc<Configuration>,
    pub Profile: LanguageProfile,
}

pub struct Filters {
    pub Languages: Vec<String>,
    pub Excludes: Vec<String>,
    pub Recursive: bool,
}

impl Filters {
    fn Excluded(&self, Location: &Path) -> bool {
        let Full = Location.to_string_lossy().replace('\\', "/");
        let Relative = Full.trim_start_matches("./");
        let Name = Location.file_name().map(|Value| Value.to_string_lossy().into_owned()).unwrap_or_default();
        self.Excludes.iter().any(|Pattern| MatchesGlob(Pattern, Relative) || MatchesGlob(Pattern, &Name))
    }

    fn Accepts(&self, Profile: &LanguageProfile) -> bool {
        self.Languages.is_empty() || self.Languages.contains(&Profile.Name)
    }
}

pub struct Discovery {
    pub Tasks: Vec<FileTask>,
    pub Failures: usize,
}

impl Discovery {
    fn Walk(&mut self, Directory: &Path, Source: &mut Resolver, Rules: &Filters) -> Result<(), String> {
        let Settings = Source.Resolve(Directory)?;
        let Reading = fs::read_dir(Directory).map_err(|Failure| format!("Cannot Read {}: {Failure}", Directory.display()))?;
        let mut Entries: Vec<fs::DirEntry> = Reading.filter_map(Result::ok).collect();
        Entries.sort_by_key(|Entry| Entry.file_name());
        for Entry in Entries {
            let Ok(Kind) = Entry.file_type() else {
                continue
            };
            let Name = Entry.file_name().to_string_lossy().into_owned();
            let Location = Entry.path();
            if Rules.Excluded(&Location) {
                continue;
            }
            if Kind.is_dir() {
                if Rules.Recursive && !Settings.IsIgnoredDirectory(&Name) {
                    if let Err(Failure) = self.Walk(&Location, Source, Rules) {
                        Logger::Error(&Failure);
                        self.Failures += 1;
                    }
                }
            } else if Kind.is_file() && !Settings.IsIgnoredFile(&Name) {
                if let Some(Profile) = Settings.LanguageFor(&Location) {
                    if Rules.Accepts(&Profile) {
                        self.Tasks.push(FileTask { Location, Settings: Arc::clone(&Settings), Profile });
                    }
                }
            }
        }
        Ok(())
    }

    fn Single(&mut self, Location: &Path, Source: &mut Resolver, Rules: &Filters) -> Result<(), String> {
        let Settings = Source.Resolve(Location.parent().unwrap_or(Path::new(".")))?;
        match Settings.LanguageFor(Location) {
            Some(Profile) if Rules.Accepts(&Profile) => {
                self.Tasks.push(FileTask { Location: Location.to_path_buf(), Settings: Arc::clone(&Settings), Profile });
            }
            Some(_) => Logger::Verbose(&format!("Filtered By Language: {}", Location.display())),
            None => Logger::Warning(&format!("Unsupported File Skipped: {}", Location.display())),
        }
        Ok(())
    }
}

pub fn Discover(Parsed: &Arguments, Source: &mut Resolver, Rules: &Filters) -> Discovery {
    let mut Found = Discovery { Tasks: Vec::new(), Failures: 0 };
    let Requests = Parsed
        .Positional
        .iter()
        .map(|Location| (Location, "Path"))
        .chain(Parsed.TargetFiles.iter().map(|Location| (Location, "File")))
        .chain(Parsed.TargetDirectories.iter().map(|Location| (Location, "Directory")));
    for (Location, Expected) in Requests {
        let Completion = if Location.is_dir() && Expected != "File" {
            Found.Walk(Location, Source, Rules)
        } else if Location.is_file() && Expected != "Directory" {
            Found.Single(Location, Source, Rules)
        } else {
            Err(format!("{Expected} Not Found: {}", Location.display()))
        };
        if let Err(Failure) = Completion {
            Logger::Error(&Failure);
            Found.Failures += 1;
        }
    }
    Found.Tasks.sort_by(|Left, Right| Left.Location.cmp(&Right.Location));
    Found.Tasks.dedup_by(|Left, Right| Left.Location == Right.Location);
    Found
}
