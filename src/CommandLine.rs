use std::path::PathBuf;

pub enum Action {
    Format,
    Help,
    Version,
    Initialize,
    ListLanguages,
}

pub struct Arguments {
    pub Action: Action,
    pub Write: bool,
    pub Check: bool,
    pub Verbose: bool,
    pub Debug: bool,
    pub ConfigurationPath: Option<PathBuf>,
    pub StandardInputName: Option<String>,
    pub Paths: Vec<PathBuf>,
}

impl Arguments {
    pub fn Parse(Values: Vec<String>) -> Result<Arguments, String> {
        let mut Parsed = Arguments {
            Action: Action::Format,
            Write: false,
            Check: false,
            Verbose: false,
            Debug: false,
            ConfigurationPath: None,
            StandardInputName: None,
            Paths: Vec::new(),
        };
        let mut Remaining = Values.into_iter();
        while let Some(Value) = Remaining.next() {
            let Is = |Flag: &str| Value.eq_ignore_ascii_case(Flag);
            if Is("--Write") {
                Parsed.Write = true;
            } else if Is("--Check") {
                Parsed.Check = true;
            } else if Is("--Verbose") {
                Parsed.Verbose = true;
            } else if Is("--Debug") {
                Parsed.Debug = true;
            } else if Is("--Help") {
                Parsed.Action = Action::Help;
            } else if Is("--Version") {
                Parsed.Action = Action::Version;
            } else if Is("--Initialize") {
                Parsed.Action = Action::Initialize;
            } else if Is("--Languages") {
                Parsed.Action = Action::ListLanguages;
            } else if Is("--Configuration") {
                let Location = Remaining.next().ok_or_else(|| "Missing File After --Configuration".to_string())?;
                Parsed.ConfigurationPath = Some(PathBuf::from(Location));
            } else if Is("--StandardInput") {
                let Name = Remaining.next().ok_or_else(|| "Missing FileName After --StandardInput".to_string())?;
                Parsed.StandardInputName = Some(Name);
            } else if Value.starts_with("--") {
                return Err(format!("Unknown Option {Value}"));
            } else {
                Parsed.Paths.push(PathBuf::from(Value));
            }
        }
        if Parsed.Write && Parsed.Check {
            return Err("Use Only One Of --Write Or --Check".to_string());
        }
        Ok(Parsed)
    }
}
