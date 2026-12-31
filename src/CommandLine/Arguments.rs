use std::path::PathBuf;

#[derive(PartialEq, Clone, Copy)]
pub enum Command {
    Format,
    Help,
    Version,
    ListSupported,
    InitializeConfiguration,
    PrintConfiguration,
}

#[derive(PartialEq, Clone, Copy)]
pub enum WriteMode {
    Preview,
    Overwrite,
    Duplicate,
    Check,
}

pub struct Arguments {
    pub Command: Command,
    pub Mode: WriteMode,
    pub Difference: bool,
    pub Backup: bool,
    pub Watch: bool,
    pub Quiet: bool,
    pub Verbose: bool,
    pub Debug: bool,
    pub Statistics: bool,
    pub Recursive: bool,
    pub UseConfiguration: bool,
    pub ConfigurationPath: Option<PathBuf>,
    pub StandardInputName: Option<String>,
    pub OutputDirectory: Option<PathBuf>,
    pub Jobs: usize,
    pub Interval: Option<u64>,
    pub PrintTarget: Option<String>,
    pub Positional: Vec<PathBuf>,
    pub TargetFiles: Vec<PathBuf>,
    pub TargetDirectories: Vec<PathBuf>,
    pub Languages: Vec<String>,
    pub Excludes: Vec<String>,
    pub Overrides: Vec<(String, String)>,
}

fn Required(Values: &mut std::vec::IntoIter<String>, Flag: &str) -> Result<String, String> {
    Values.next().ok_or_else(|| format!("Missing Value After {Flag}"))
}

fn Separated(Value: &str) -> Vec<String> {
    Value.split(',').map(str::trim).filter(|Part| !Part.is_empty()).map(str::to_string).collect()
}

fn Numeric(Value: &str, Flag: &str) -> Result<u64, String> {
    Value.parse::<u64>().map_err(|_| format!("{Flag} Needs A Number, Found {Value}"))
}

impl Arguments {
    fn Defaults() -> Arguments {
        Arguments {
            Command: Command::Format,
            Mode: WriteMode::Preview,
            Difference: false,
            Backup: false,
            Watch: false,
            Quiet: false,
            Verbose: false,
            Debug: false,
            Statistics: false,
            Recursive: true,
            UseConfiguration: true,
            ConfigurationPath: None,
            StandardInputName: None,
            OutputDirectory: None,
            Jobs: 0,
            Interval: None,
            PrintTarget: None,
            Positional: Vec::new(),
            TargetFiles: Vec::new(),
            TargetDirectories: Vec::new(),
            Languages: Vec::new(),
            Excludes: Vec::new(),
            Overrides: Vec::new(),
        }
    }

    fn SetMode(&mut self, Mode: WriteMode) -> Result<(), String> {
        if self.Mode != WriteMode::Preview && self.Mode != Mode {
            return Err("Use Only One Of -overwrite, -copy Or -check".to_string());
        }
        self.Mode = Mode;
        Ok(())
    }

    fn Override(&mut self, Key: &str, Value: &str) {
        self.Overrides.push((Key.to_string(), Value.to_string()));
    }

    pub fn Parse(Values: Vec<String>) -> Result<Arguments, String> {
        let mut Parsed = Arguments::Defaults();
        let mut Rest = Values.into_iter();
        while let Some(Argument) = Rest.next() {
            match Argument.as_str() {
                "-overwrite" => Parsed.SetMode(WriteMode::Overwrite)?,
                "-copy" => Parsed.SetMode(WriteMode::Duplicate)?,
                "-check" => Parsed.SetMode(WriteMode::Check)?,
                "-diff" => Parsed.Difference = true,
                "-backup" => Parsed.Backup = true,
                "-watch" => Parsed.Watch = true,
                "-quiet" => Parsed.Quiet = true,
                "-verbose" => Parsed.Verbose = true,
                "-debug" => Parsed.Debug = true,
                "-stats" => Parsed.Statistics = true,
                "-no-recursive" => Parsed.Recursive = false,
                "-no-config" => Parsed.UseConfiguration = false,
                "-help" => Parsed.Command = Command::Help,
                "-version" => Parsed.Command = Command::Version,
                "-list-supported" => Parsed.Command = Command::ListSupported,
                "-init-config" => Parsed.Command = Command::InitializeConfiguration,
                "-print-config" => {
                    Parsed.Command = Command::PrintConfiguration;
                    Parsed.PrintTarget = Some(Required(&mut Rest, &Argument)?);
                }
                "-target-file" => {
                    let Value = Required(&mut Rest, &Argument)?;
                    Parsed.TargetFiles.extend(Separated(&Value).into_iter().map(PathBuf::from));
                }
                "-target-dir" => {
                    let Value = Required(&mut Rest, &Argument)?;
                    Parsed.TargetDirectories.extend(Separated(&Value).into_iter().map(PathBuf::from));
                }
                "-language" => {
                    let Value = Required(&mut Rest, &Argument)?;
                    Parsed.Languages.extend(Separated(&Value));
                }
                "-exclude" => {
                    let Value = Required(&mut Rest, &Argument)?;
                    Parsed.Excludes.extend(Separated(&Value));
                }
                "-config" => Parsed.ConfigurationPath = Some(PathBuf::from(Required(&mut Rest, &Argument)?)),
                "-output-dir" => Parsed.OutputDirectory = Some(PathBuf::from(Required(&mut Rest, &Argument)?)),
                "-stdin" => Parsed.StandardInputName = Some(Required(&mut Rest, &Argument)?),
                "-jobs" => Parsed.Jobs = Numeric(&Required(&mut Rest, &Argument)?, &Argument)? as usize,
                "-interval" => Parsed.Interval = Some(Numeric(&Required(&mut Rest, &Argument)?, &Argument)?),
                "-set" => {
                    let Value = Required(&mut Rest, &Argument)?;
                    let Some((Key, Setting)) = Value.split_once('=') else {
                        return Err(format!("-set Needs Key=Value, Found {Value}"))
                    };
                    Parsed.Override(Key.trim(), Setting.trim());
                }
                "-line-width" => {
                    let Value = Required(&mut Rest, &Argument)?;
                    Numeric(&Value, &Argument)?;
                    Parsed.Override("PrintWidth", &Value);
                }
                "-indent-size" => {
                    let Value = Required(&mut Rest, &Argument)?;
                    Numeric(&Value, &Argument)?;
                    Parsed.Override("IndentSize", &Value);
                }
                "-use-tabs" => Parsed.Override("UseTabs", "true"),
                "-end-of-line" => {
                    let Value = Required(&mut Rest, &Argument)?;
                    Parsed.Override("EndOfLine", &Value);
                }
                Unknown if Unknown.starts_with('-') && Unknown.len() > 1 => return Err(format!("Unknown Option {Unknown}")),
                _ => Parsed.Positional.push(PathBuf::from(&Argument)),
            }
        }
        if Parsed.Backup && Parsed.Mode != WriteMode::Overwrite {
            return Err("-backup Needs -overwrite".to_string());
        }
        if Parsed.Watch && Parsed.Mode == WriteMode::Preview {
            return Err("-watch Needs -overwrite, -copy Or -check".to_string());
        }
        let Untargeted = Parsed.Positional.is_empty() && Parsed.TargetFiles.is_empty() && Parsed.TargetDirectories.is_empty();
        if Untargeted && !Parsed.Languages.is_empty() {
            Parsed.Positional.push(PathBuf::from("."));
        }
        Ok(Parsed)
    }
}
