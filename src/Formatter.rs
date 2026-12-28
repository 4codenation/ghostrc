use crate::Configuration::{Configuration, LanguageProfile};
use crate::Engine::{Brace, Markdown, Markup, Plain, Python, Shell, Yaml};
use crate::Layout::{Finalize, FormatOptions};
use crate::Lexer::{CharacterKind, Scan, SyntaxRules};

fn Literals(Source: &str, Rules: &SyntaxRules) -> String {
    let mut Collected = String::new();
    for Line in Scan(Source, Rules) {
        for (Character, Kind) in Line.Characters.iter().zip(Line.Kinds.iter()) {
            if *Kind == CharacterKind::Text {
                Collected.push(*Character);
            }
        }
        if Line.EndsInText {
            Collected.push('\n');
        }
    }
    Collected
}

fn Verify(Original: &str, Formatted: &str, Rules: &SyntaxRules, CompareLiterals: bool) -> Result<(), String> {
    let Visible = |Character: &char| !Character.is_whitespace();
    if !Original.chars().filter(Visible).eq(Formatted.chars().filter(Visible)) {
        return Err("Integrity Check Failed: Content Would Change".to_string());
    }
    if CompareLiterals && Literals(Original, Rules) != Literals(Formatted, Rules) {
        return Err("Integrity Check Failed: Text Literal Would Change".to_string());
    }
    Ok(())
}

pub fn FormatSource(Source: &str, Profile: &LanguageProfile, Settings: &Configuration) -> Result<String, String> {
    let (Mark, Body) = match Source.strip_prefix('\u{feff}') {
        Some(Rest) => ("\u{feff}", Rest),
        None => ("", Source),
    };
    let Normalized = Body.replace("\r\n", "\n");
    let Options = FormatOptions::FromProfile(Profile);
    let Rules = SyntaxRules::FromProfile(Profile);
    let Marker = Profile.Text("PreserveWhenContains");
    let Engine = if !Marker.is_empty() && Normalized.contains(&Marker) { "Whitespace".to_string() } else { Profile.Text("Engine") };
    let Lines = match Engine.as_str() {
        "CurlyBrace" => Brace::Format(&Normalized, &Options, &Rules, 0),
        "Indentation" => Python::Format(&Normalized, &Options, &Rules),
        "ShellKeyword" => Shell::Format(&Normalized, &Options, &Rules),
        "Yaml" => Yaml::Format(&Normalized, &Options),
        "Markup" => Markup::Format(&Normalized, Profile, Settings, &Options),
        "Markdown" => Markdown::Format(&Normalized, &Options),
        "Whitespace" => Plain::Format(&Normalized, &Rules),
        Unknown => return Err(format!("Unknown Engine {Unknown} For Language {}", Profile.Name)),
    };
    let Formatted = Finalize(Lines, &Options, Normalized.ends_with('\n'));
    let CompareLiterals = matches!(Engine.as_str(), "CurlyBrace" | "Indentation" | "ShellKeyword" | "Whitespace");
    Verify(&Normalized, &Formatted, &Rules, CompareLiterals)?;
    let Windows = Options.EndOfLine == "CarriageReturnLineFeed" || (Options.EndOfLine == "Auto" && Body.contains("\r\n"));
    let Output = if Windows { Formatted.replace('\n', "\r\n") } else { Formatted };
    Ok(format!("{Mark}{Output}"))
}
