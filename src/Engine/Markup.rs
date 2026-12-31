use crate::Configuration::Options::FormatOptions;
use crate::Configuration::Profile::LanguageProfile;
use crate::Configuration::Settings::Configuration;
use crate::Engine::Code::Model;
use crate::Lexing::Scanner::SyntaxRules;
use crate::Pipeline::Finalize::OutputLine;
use crate::Support::Text::IndentLevel;

struct Tag {
    Name: String,
    Level: usize,
    Quote: Option<char>,
    Attributes: String,
}

enum Mode {
    Content,
    Tag(Tag),
    Comment(&'static str),
    Preformatted(String),
}

struct Document {
    VoidElements: Vec<String>,
    PreformattedElements: Vec<String>,
    OptionalCloseElements: Vec<String>,
    EmbeddedElements: Vec<(String, String)>,
    ScriptTypes: Vec<String>,
    CaseSensitive: bool,
    Stack: Vec<String>,
    Mode: Mode,
}

fn ReadName(Text: &str) -> &str {
    let End = Text.find(|Character: char| Character.is_whitespace() || matches!(Character, '/' | '>' | '<')).unwrap_or(Text.len());
    &Text[..End]
}

fn ScriptType(Attributes: &str) -> Option<String> {
    let Padded = format!(" {}", Attributes.to_ascii_lowercase());
    let Start = Padded.find(" type=")? + 6;
    let Value = Padded[Start..].trim_start_matches(|Character: char| matches!(Character, '"' | '\''));
    Value.split(|Character: char| Character.is_whitespace() || matches!(Character, '"' | '\'')).next().map(str::to_string)
}

impl Document {
    fn New(Profile: &LanguageProfile) -> Document {
        Document {
            VoidElements: Profile.List("VoidElements"),
            PreformattedElements: Profile.List("PreformattedElements"),
            OptionalCloseElements: Profile.List("OptionalCloseElements"),
            EmbeddedElements: Profile.Mapping("EmbeddedElements"),
            ScriptTypes: Profile.List("ScriptTypes"),
            CaseSensitive: Profile.Flag("CaseSensitive"),
            Stack: Vec::new(),
            Mode: Mode::Content,
        }
    }

    fn Normalize(&self, Name: &str) -> String {
        if self.CaseSensitive {
            Name.to_string()
        } else {
            Name.to_ascii_lowercase()
        }
    }

    fn IsEmbedded(&self, Name: &str) -> bool {
        self.EmbeddedElements.iter().any(|(Known, _)| Known == Name)
    }

    fn EmbeddedLanguage(&self, Name: &str, Attributes: &str) -> Option<String> {
        if let Some(Type) = ScriptType(Attributes) {
            if !self.ScriptTypes.contains(&Type) {
                return None;
            }
        }
        self.EmbeddedElements.iter().find(|(Known, _)| Known == Name).map(|(_, Language)| Language.clone())
    }

    fn CloseOptional(&mut self, Name: &String) {
        if self.OptionalCloseElements.contains(Name) && self.Stack.last() == Some(Name) {
            self.Stack.pop();
        }
    }

    fn ContentLevel(&mut self, Trimmed: &str) -> usize {
        if let Some(After) = Trimmed.strip_prefix("</") {
            let Name = self.Normalize(ReadName(After));
            return self.Stack.iter().rposition(|Open| *Open == Name).unwrap_or(self.Stack.len());
        }
        if let Some(After) = Trimmed.strip_prefix('<') {
            let Name = self.Normalize(ReadName(After));
            self.CloseOptional(&Name);
        }
        self.Stack.len()
    }

    fn Open(&mut self, Current: Tag, AtEnd: bool) -> Option<(String, String)> {
        if Current.Attributes.trim_end().ends_with('/') || self.VoidElements.contains(&Current.Name) {
            return None;
        }
        self.CloseOptional(&Current.Name);
        self.Stack.push(Current.Name.clone());
        let Embedded = self.IsEmbedded(&Current.Name);
        if Embedded && AtEnd {
            return Some((Current.Name, Current.Attributes));
        }
        if Embedded || self.PreformattedElements.contains(&Current.Name) {
            self.Mode = Mode::Preformatted(Current.Name);
        }
        None
    }

    fn Scan(&mut self, Text: &str, Level: usize) -> Option<(String, String)> {
        let mut Position = 0;
        let mut Started = None;
        while Position < Text.len() {
            let Rest = &Text[Position..];
            let Some(Character) = Rest.chars().next() else {
                break
            };
            match std::mem::replace(&mut self.Mode, Mode::Content) {
                Mode::Comment(Terminator) => match Rest.find(Terminator) {
                    Some(Found) => Position += Found + Terminator.len(),
                    None => {
                        self.Mode = Mode::Comment(Terminator);
                        break;
                    }
                },
                Mode::Preformatted(Name) => match Rest.to_ascii_lowercase().find(&format!("</{}", Name.to_ascii_lowercase())) {
                    Some(Found) => Position += Found,
                    None => {
                        self.Mode = Mode::Preformatted(Name);
                        break;
                    }
                },
                Mode::Tag(mut Current) => {
                    Position += Character.len_utf8();
                    match Current.Quote {
                        Some(Quote) => {
                            if Character == Quote {
                                Current.Quote = None;
                            }
                            Current.Attributes.push(Character);
                            self.Mode = Mode::Tag(Current);
                        }
                        None if Character == '>' => {
                            Started = self.Open(Current, Position == Text.len());
                        }
                        None => {
                            if matches!(Character, '"' | '\'') {
                                Current.Quote = Some(Character);
                            }
                            Current.Attributes.push(Character);
                            self.Mode = Mode::Tag(Current);
                        }
                    }
                }
                Mode::Content => {
                    if Rest.starts_with("<!--") {
                        self.Mode = Mode::Comment("-->");
                        Position += 4;
                    } else if Rest.starts_with("<![CDATA[") {
                        self.Mode = Mode::Comment("]]>");
                        Position += 9;
                    } else if let Some(After) = Rest.strip_prefix("</") {
                        let Written = ReadName(After);
                        let Name = self.Normalize(Written);
                        if let Some(Depth) = self.Stack.iter().rposition(|Open| *Open == Name) {
                            self.Stack.truncate(Depth);
                        }
                        Position += 2 + Written.len();
                    } else if let Some(After) = Rest.strip_prefix('<') {
                        let Written = ReadName(After);
                        if Written.starts_with(|First: char| First.is_alphabetic()) {
                            self.Mode = Mode::Tag(Tag { Name: self.Normalize(Written), Level, Quote: None, Attributes: String::new() });
                        }
                        Position += 1 + Written.len();
                    } else {
                        Position += Character.len_utf8();
                    }
                }
            }
        }
        if let Mode::Tag(Current) = &mut self.Mode {
            Current.Attributes.push(' ');
        }
        Started
    }
}

pub fn Format(Source: &str, Profile: &LanguageProfile, Settings: &Configuration, Options: &FormatOptions) -> Vec<OutputLine> {
    let mut Page = Document::New(Profile);
    let Lines: Vec<&str> = Source.strip_suffix('\n').unwrap_or(Source).split('\n').collect();
    let mut Output = Vec::with_capacity(Lines.len());
    let mut Index = 0;
    while Index < Lines.len() {
        let Raw = Lines[Index];
        let Trimmed = Raw.trim_matches(|Character: char| Character.is_ascii_whitespace());
        let Known = match &Page.Mode {
            Mode::Preformatted(_) | Mode::Comment(_) => Some((Page.Stack.len(), true)),
            Mode::Tag(Current) => {
                let Closing = Trimmed.starts_with('>') || Trimmed.starts_with("/>");
                let Level = if Closing {
                    Current.Level
                } else {
                    Current.Level + 1
                };
                Some((Level, Current.Quote.is_some()))
            }
            Mode::Content => None,
        };
        let (Level, Protected) = match Known {
            Some(Found) => Found,
            None => (Page.ContentLevel(Trimmed), false),
        };
        if Protected {
            Output.push(OutputLine::Protected(Raw.to_string()));
        } else if Trimmed.is_empty() {
            Output.push(OutputLine::default());
        } else {
            Output.push(OutputLine::Plain(format!("{}{Trimmed}", IndentLevel(Level, Options))));
        }
        if let Some((Name, Attributes)) = Page.Scan(Raw.trim_end(), Level) {
            let Closing = format!("</{}", Name.to_ascii_lowercase());
            let End = Lines
                .iter()
                .enumerate()
                .skip(Index + 1)
                .find(|(_, Line)| Line.trim_start().to_ascii_lowercase().starts_with(&Closing))
                .map(|(Position, _)| Position);
            let Inner = Page.EmbeddedLanguage(&Name, &Attributes).and_then(|Language| Settings.LanguageNamed(&Language));
            match (End, Inner) {
                (Some(End), Some(Language)) => {
                    let Block = Lines[Index + 1..End].join("\n");
                    if !Block.is_empty() {
                        let mut InnerOptions = FormatOptions::FromProfile(&Language);
                        InnerOptions.TrailingComma = "Keep".to_string();
                        let InnerRules = SyntaxRules::FromProfile(&Language);
                        Output.extend(Model::Format(&Block, &InnerOptions, &InnerRules, &Language.Text("BlockStyle"), false, Page.Stack.len()));
                    }
                    Index = End;
                    continue;
                }
                _ => Page.Mode = Mode::Preformatted(Name),
            }
        }
        Index += 1;
    }
    Output
}
