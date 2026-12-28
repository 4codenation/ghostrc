use std::fs;
use std::path::{Path, PathBuf};

use crate::Json::{JsonParser, JsonValue};
use crate::Logger;

pub const DefaultConfigurationText: &str = include_str!("../Resources/DefaultConfiguration.json");
pub const ConfigurationFileNames: [&str; 2] = [".ghostrc", ".ghostrc.json"];

pub struct Configuration {
    Defaults: JsonValue,
    User: JsonValue,
}

#[derive(Clone)]
pub struct LanguageProfile {
    pub Name: String,
    Layers: Vec<JsonValue>,
}

impl LanguageProfile {
    fn Find(&self, Key: &str) -> Option<&JsonValue> {
        self.Layers.iter().rev().find_map(|Layer| Layer.Get(Key))
    }

    pub fn Flag(&self, Key: &str) -> bool {
        self.Find(Key).and_then(JsonValue::AsBoolean).unwrap_or(false)
    }

    pub fn Number(&self, Key: &str) -> usize {
        self.Find(Key).and_then(JsonValue::AsNumber).map_or(0, |Value| Value.max(0.0) as usize)
    }

    pub fn Text(&self, Key: &str) -> String {
        self.Find(Key).and_then(JsonValue::AsText).unwrap_or_default().to_string()
    }

    pub fn List(&self, Key: &str) -> Vec<String> {
        let Values = match self.Find(Key) {
            Some(Value) => Value.AsList(),
            None => return Vec::new(),
        };
        Values.iter().filter_map(JsonValue::AsText).filter(|Value| !Value.is_empty()).map(str::to_string).collect()
    }

    pub fn Pairs(&self, Key: &str) -> Vec<(String, String)> {
        let Values = match self.Find(Key) {
            Some(Value) => Value.AsList(),
            None => return Vec::new(),
        };
        Values
            .iter()
            .filter_map(|Value| match Value.AsList() {
                [Open, Close] => Some((Open.AsText()?.to_string(), Close.AsText()?.to_string())),
                _ => None,
            })
            .filter(|(Open, Close)| !Open.is_empty() && !Close.is_empty())
            .collect()
    }

    pub fn Mapping(&self, Key: &str) -> Vec<(String, String)> {
        let Entries = match self.Find(Key) {
            Some(Value) => Value.Entries(),
            None => return Vec::new(),
        };
        Entries.iter().filter_map(|(Name, Value)| Some((Name.clone(), Value.AsText()?.to_string()))).collect()
    }
}

impl Configuration {
    pub fn Load(UserPath: Option<&Path>) -> Result<Configuration, String> {
        let Defaults = JsonParser::Parse(DefaultConfigurationText).map_err(|Failure| format!("Invalid Default Configuration: {Failure}"))?;
        let User = match UserPath {
            Some(Location) => {
                let Content = fs::read_to_string(Location).map_err(|Failure| format!("Cannot Read {}: {Failure}", Location.display()))?;
                JsonParser::Parse(Content.trim_start_matches('\u{feff}')).map_err(|Failure| format!("Invalid Configuration {}: {Failure}", Location.display()))?
            }
            None => JsonValue::Object(Vec::new()),
        };
        if !matches!(User, JsonValue::Object(_)) {
            return Err("Configuration Must Be A JSON Object".to_string());
        }
        let Loaded = Configuration { Defaults, User };
        Loaded.ReportUnknownKeys();
        Ok(Loaded)
    }

    fn ReportUnknownKeys(&self) {
        let mut Known: Vec<&str> = self.Defaults.Entries().iter().map(|(Name, _)| Name.as_str()).collect();
        if let Some(Languages) = self.Defaults.Get("Languages") {
            for (_, Settings) in Languages.Entries() {
                Known.extend(Settings.Entries().iter().map(|(Name, _)| Name.as_str()));
            }
        }
        let mut Used: Vec<&str> = self.User.Entries().iter().map(|(Name, _)| Name.as_str()).collect();
        if let Some(Languages) = self.User.Get("Languages") {
            for (_, Settings) in Languages.Entries() {
                Used.extend(Settings.Entries().iter().map(|(Name, _)| Name.as_str()));
            }
        }
        for Name in Used {
            if !Known.contains(&Name) {
                Logger::Warning(&format!("Unknown Configuration Key {Name}"));
            }
        }
    }

    pub fn LanguageNames(&self) -> Vec<String> {
        let mut Names: Vec<String> = Vec::new();
        for Root in [&self.Defaults, &self.User] {
            if let Some(Languages) = Root.Get("Languages") {
                for (Name, _) in Languages.Entries() {
                    if !Names.contains(Name) {
                        Names.push(Name.clone());
                    }
                }
            }
        }
        Names
    }

    fn LanguageEntry(&self, Name: &str, Key: &str) -> &[JsonValue] {
        match [&self.User, &self.Defaults].into_iter().find_map(|Root| Root.Get("Languages")?.Get(Name)?.Get(Key)) {
            Some(Value) => Value.AsList(),
            None => &[],
        }
    }

    pub fn LanguageNamed(&self, Name: &str) -> Option<LanguageProfile> {
        let Builtin = self.Defaults.Get("Languages").and_then(|Languages| Languages.Get(Name));
        let Custom = self.User.Get("Languages").and_then(|Languages| Languages.Get(Name));
        if Builtin.is_none() && Custom.is_none() {
            return None;
        }
        let Empty = JsonValue::Object(Vec::new());
        let Layers = vec![
            self.Defaults.clone(),
            self.User.clone(),
            Builtin.cloned().unwrap_or_else(|| Empty.clone()),
            Custom.cloned().unwrap_or(Empty),
        ];
        Some(LanguageProfile { Name: Name.to_string(), Layers })
    }

    pub fn LanguageFor(&self, FilePath: &Path) -> Option<LanguageProfile> {
        let FileName = FilePath.file_name()?.to_str()?;
        let Extension = FilePath.extension().and_then(|Value| Value.to_str()).unwrap_or_default();
        let Names = self.LanguageNames();
        let Matched = Names
            .iter()
            .find(|Name| self.LanguageEntry(Name, "FileNames").iter().any(|Value| Value.AsText() == Some(FileName)))
            .or_else(|| {
                Names.iter().find(|Name| {
                    self.LanguageEntry(Name, "Extensions").iter().any(|Value| Value.AsText().map_or(false, |Known| Known.eq_ignore_ascii_case(Extension)))
                })
            })?;
        self.LanguageNamed(Matched)
    }

    fn RootList(&self, Key: &str) -> Vec<&str> {
        self.User
            .Get(Key)
            .or_else(|| self.Defaults.Get(Key))
            .map(|Value| Value.AsList().iter().filter_map(JsonValue::AsText).collect())
            .unwrap_or_default()
    }

    pub fn IsIgnoredDirectory(&self, Name: &str) -> bool {
        self.RootList("IgnorePaths").contains(&Name)
    }

    pub fn IsIgnoredFile(&self, Name: &str) -> bool {
        self.RootList("IgnoreSuffixes").iter().any(|Suffix| Name.ends_with(Suffix))
    }
}

pub fn Locate(StartDirectory: &Path) -> Option<PathBuf> {
    let Directory = if StartDirectory.as_os_str().is_empty() { Path::new(".") } else { StartDirectory };
    let Absolute = fs::canonicalize(Directory).ok()?;
    Absolute
        .ancestors()
        .flat_map(|Ancestor| ConfigurationFileNames.iter().map(move |Name| Ancestor.join(Name)))
        .find(|Candidate| Candidate.is_file())
}
