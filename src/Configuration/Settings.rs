use std::fs;
use std::path::{Path, PathBuf};

use crate::Configuration::Profile::LanguageProfile;
use crate::Support::Json::{JsonParser, JsonValue};
use crate::Support::Logger;

pub const DefaultSettingsText: &str = include_str!("../../Resources/Settings.json");
pub const LanguageTableText: &str = include_str!("../../Resources/Languages.json");
pub const ConfigurationFileNames: [&str; 2] = [".ghostrc", ".ghostrc.json"];

pub struct Configuration {
    Defaults: JsonValue,
    Table: JsonValue,
    User: JsonValue,
    Overrides: JsonValue,
}

fn ScalarValue(Text: &str) -> JsonValue {
    if Text.eq_ignore_ascii_case("true") {
        JsonValue::Boolean(true)
    } else if Text.eq_ignore_ascii_case("false") {
        JsonValue::Boolean(false)
    } else if let Ok(Number) = Text.parse::<f64>() {
        JsonValue::Number(Number)
    } else {
        JsonValue::Text(Text.to_string())
    }
}

impl Configuration {
    pub fn Load(UserPath: Option<&Path>, Overrides: &[(String, String)]) -> Result<Configuration, String> {
        let Defaults = JsonParser::Parse(DefaultSettingsText).map_err(|Failure| format!("Invalid Default Settings: {Failure}"))?;
        let Table = JsonParser::Parse(LanguageTableText).map_err(|Failure| format!("Invalid Language Table: {Failure}"))?;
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
        let Overrides = JsonValue::Object(Overrides.iter().map(|(Name, Value)| (Name.clone(), ScalarValue(Value))).collect());
        let Loaded = Configuration { Defaults, Table, User, Overrides };
        Loaded.ReportUnknownKeys();
        Ok(Loaded)
    }

    fn ReportUnknownKeys(&self) {
        let mut Known: Vec<&str> = self.Defaults.Entries().iter().map(|(Name, _)| Name.as_str()).collect();
        for (_, Language) in self.Table.Entries() {
            Known.extend(Language.Entries().iter().map(|(Name, _)| Name.as_str()));
        }
        let mut Used: Vec<&str> = self.User.Entries().iter().chain(self.Overrides.Entries().iter()).map(|(Name, _)| Name.as_str()).collect();
        if let Some(Languages) = self.User.Get("Languages") {
            for (_, Language) in Languages.Entries() {
                Used.extend(Language.Entries().iter().map(|(Name, _)| Name.as_str()));
            }
        }
        for Name in Used {
            if !Known.contains(&Name) {
                Logger::Warning(&format!("Unknown Configuration Key {Name}"));
            }
        }
    }

    fn CustomLanguage(&self, Name: &str) -> Option<&JsonValue> {
        self.User.Get("Languages").and_then(|Languages| Languages.Get(Name))
    }

    pub fn LanguageNames(&self) -> Vec<String> {
        let mut Names: Vec<String> = self.Table.Entries().iter().map(|(Name, _)| Name.clone()).collect();
        if let Some(Languages) = self.User.Get("Languages") {
            for (Name, _) in Languages.Entries() {
                if !Names.contains(Name) {
                    Names.push(Name.clone());
                }
            }
        }
        Names
    }

    fn Listed(&self, Name: &str, Key: &str) -> Vec<&str> {
        let Found = self.CustomLanguage(Name).and_then(|Language| Language.Get(Key)).or_else(|| self.Table.Get(Name).and_then(|Language| Language.Get(Key)));
        match Found {
            Some(Value) => Value.AsList().iter().filter_map(JsonValue::AsText).collect(),
            None => Vec::new(),
        }
    }

    pub fn LanguageNamed(&self, Name: &str) -> Option<LanguageProfile> {
        let Builtin = self.Table.Get(Name);
        let Custom = self.CustomLanguage(Name);
        if Builtin.is_none() && Custom.is_none() {
            return None;
        }
        let Empty = JsonValue::Object(Vec::new());
        let Layers = vec![self.Defaults.clone(), self.User.clone(), Builtin.cloned().unwrap_or_else(|| Empty.clone()), Custom.cloned().unwrap_or(Empty), self.Overrides.clone(),];
        Some(LanguageProfile { Name: Name.to_string(), Layers })
    }

    pub fn ResolveLanguage(&self, Query: &str) -> Option<String> {
        let Names = self.LanguageNames();
        let Matched = Names
            .iter()
            .find(|Name| Name.eq_ignore_ascii_case(Query))
            .or_else(|| Names.iter().find(|Name| self.Listed(Name, "Aliases").iter().any(|Known| Known.eq_ignore_ascii_case(Query))))
            .or_else(|| Names.iter().find(|Name| self.Listed(Name, "Extensions").iter().any(|Known| Known.eq_ignore_ascii_case(Query))));
        Matched.cloned()
    }

    pub fn LanguageFor(&self, FilePath: &Path) -> Option<LanguageProfile> {
        let FileName = FilePath.file_name()?.to_str()?;
        let Extension = FilePath.extension().and_then(|Value| Value.to_str()).unwrap_or_default();
        let Names = self.LanguageNames();
        let Matched = Names
            .iter()
            .find(|Name| self.Listed(Name, "FileNames").contains(&FileName))
            .or_else(|| Names.iter().find(|Name| self.Listed(Name, "Extensions").iter().any(|Known| Known.eq_ignore_ascii_case(Extension))))?;
        self.LanguageNamed(Matched)
    }

    pub fn Setting(&self, Key: &str) -> Option<&JsonValue> {
        self.Overrides.Get(Key).or_else(|| self.User.Get(Key)).or_else(|| self.Defaults.Get(Key))
    }

    fn SettingList(&self, Key: &str) -> Vec<&str> {
        self.Setting(Key).map(|Value| Value.AsList().iter().filter_map(JsonValue::AsText).collect()).unwrap_or_default()
    }

    pub fn IsIgnoredDirectory(&self, Name: &str) -> bool {
        self.SettingList("IgnorePaths").contains(&Name)
    }

    pub fn IsIgnoredFile(&self, Name: &str) -> bool {
        self.SettingList("IgnoreSuffixes").iter().any(|Suffix| Name.ends_with(Suffix))
    }
}

pub fn Locate(StartDirectory: &Path) -> Option<PathBuf> {
    let Directory = if StartDirectory.as_os_str().is_empty() {
        Path::new(".")
    } else {
        StartDirectory
    };
    let Absolute = fs::canonicalize(Directory).ok()?;
    Absolute
        .ancestors()
        .flat_map(|Ancestor| ConfigurationFileNames.iter().map(move |Name| Ancestor.join(Name)))
        .find(|Candidate| Candidate.is_file())
}
