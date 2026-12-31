use crate::Configuration::Options::FormatOptions;
use crate::Configuration::Profile::LanguageProfile;
use crate::Configuration::Settings::Configuration;
use crate::Engine::Code::Model;
use crate::Engine::{Markdown, Markup, Shell, Whitespace, Yaml};
use crate::Lexing::Scanner::SyntaxRules;
use crate::Pipeline::Finalize::Finalize;
use crate::Pipeline::Integrity::{VerifyCharacters, VerifyTokens};

pub fn FormatSource(Source: &str, Profile: &LanguageProfile, Settings: &Configuration) -> Result<String, String> {
    let (Mark, Body) = match Source.strip_prefix('\u{feff}') {
        Some(Rest) => ("\u{feff}", Rest),
        None => ("", Source),
    };
    let Normalized = Body.replace("\r\n", "\n");
    let Options = FormatOptions::FromProfile(Profile);
    let Rules = SyntaxRules::FromProfile(Profile);
    let Marker = Profile.Text("PreserveWhenContains");
    let Engine = if !Marker.is_empty() && Normalized.contains(&Marker) {
        "Whitespace".to_string()
    } else {
        Profile.Text("Engine")
    };
    let Style = Profile.Text("BlockStyle");
    let Offside = Engine == "Indentation";
    let Lines = match Engine.as_str() {
        "CurlyBrace" | "Indentation" => Model::Format(&Normalized, &Options, &Rules, &Style, Offside, 0),
        "ShellKeyword" => Shell::Format(&Normalized, &Options, &Rules),
        "Yaml" => Yaml::Format(&Normalized, &Options),
        "Markup" => Markup::Format(&Normalized, Profile, Settings, &Options),
        "Markdown" => Markdown::Format(&Normalized, &Options),
        "Whitespace" => Whitespace::Format(&Normalized, &Rules),
        Unknown => return Err(format!("Unknown Engine {Unknown} For Language {}", Profile.Name)),
    };
    let Formatted = Finalize(Lines, &Options, Normalized.ends_with('\n'));
    match Engine.as_str() {
        "CurlyBrace" | "Indentation" => VerifyTokens(&Normalized, &Formatted, &Rules, Offside)?,
        "ShellKeyword" | "Whitespace" => VerifyCharacters(&Normalized, &Formatted, &Rules, true)?,
        _ => VerifyCharacters(&Normalized, &Formatted, &Rules, false)?,
    }
    let Windows = Options.EndOfLine == "CarriageReturnLineFeed" || (Options.EndOfLine == "Auto" && Body.contains("\r\n"));
    let Output = if Windows {
        Formatted.replace('\n', "\r\n")
    } else {
        Formatted
    };
    Ok(format!("{Mark}{Output}"))
}
