use crate::Configuration::Options::FormatOptions;
use crate::Pipeline::Finalize::OutputLine;

#[derive(Clone, Copy)]
struct Region {
    Parent: usize,
    Formatted: usize,
    Quote: Option<char>,
}

fn ClosingQuote(Text: &str, Quote: char) -> bool {
    let mut Characters = Text.chars().peekable();
    while let Some(Character) = Characters.next() {
        if Quote == '"' && Character == '\\' {
            Characters.next();
        } else if Character == Quote {
            if Quote == '\'' && Characters.peek() == Some(&'\'') {
                Characters.next();
            } else {
                return true;
            }
        }
    }
    false
}

fn OpensQuote(Content: &str) -> Option<char> {
    let Value = if Content.starts_with('"') || Content.starts_with('\'') {
        Content
    } else {
        Content.split_once(": ").map(|(_, Value)| Value.trim_start())?
    };
    let Quote = Value.chars().next().filter(|Character| matches!(Character, '"' | '\''))?;
    if ClosingQuote(&Value[1..], Quote) {
        None
    } else {
        Some(Quote)
    }
}

fn StartsBlockScalar(Content: &str) -> bool {
    let Cleaned = Content.split(" #").next().unwrap_or(Content).trim_end();
    let Some(Indicator) = Cleaned.split_whitespace().last() else {
        return false
    };
    if !(Indicator.starts_with('|') || Indicator.starts_with('>')) {
        return false;
    }
    if !Indicator.chars().skip(1).all(|Character| Character.is_ascii_digit() || matches!(Character, '+' | '-')) {
        return false;
    }
    let Before = Cleaned[..Cleaned.len() - Indicator.len()].trim_end();
    Before.is_empty()
        || Before.ends_with(':')
        || Before.ends_with('-')
        || Before.split_whitespace().last().map_or(false, |Word| Word.starts_with('!') || Word.starts_with('&'))
}

fn Place(Levels: &[(usize, usize)], Indent: usize, Size: usize) -> usize {
    let Some(Position) = Levels.iter().rposition(|(Original, _)| *Original <= Indent) else {
        return 0
    };
    let (Original, Formatted) = Levels[Position];
    if Original == Indent {
        Formatted
    } else if Position + 1 == Levels.len() {
        Formatted + Size
    } else {
        Formatted + Indent - Original
    }
}

fn Shift(Raw: &str, Indent: usize, Active: Region) -> String {
    let Content = &Raw[Indent..];
    if Content.is_empty() {
        return Raw.to_string();
    }
    let Width = (Indent + Active.Formatted).saturating_sub(Active.Parent);
    format!("{}{Content}", " ".repeat(Width))
}

pub fn Format(Source: &str, Options: &FormatOptions) -> Vec<OutputLine> {
    let mut Levels: Vec<(usize, usize)> = Vec::new();
    let mut Scalar: Option<Region> = None;
    let mut Verbatim = false;
    let mut Output = Vec::new();
    for Raw in Source.strip_suffix('\n').unwrap_or(Source).split('\n') {
        let Content = Raw.trim_start_matches(' ');
        let Indent = Raw.len() - Content.len();
        if Verbatim {
            Output.push(OutputLine::Protected(Raw.to_string()));
            continue;
        }
        if let Some(Active) = Scalar {
            if Active.Quote.is_some() || Content.trim().is_empty() || Indent > Active.Parent {
                Output.push(OutputLine::Protected(Shift(Raw, Indent, Active)));
                if Active.Quote.map_or(false, |Quote| ClosingQuote(Content, Quote)) {
                    Scalar = None;
                }
                continue;
            }
            Scalar = None;
        }
        if Content.trim().is_empty() {
            Output.push(OutputLine::default());
            continue;
        }
        if Content.starts_with('\t') {
            Output.push(OutputLine::Protected(Raw.to_string()));
            continue;
        }
        if Indent == 0 && (Content.starts_with("---") || Content.starts_with("...")) {
            Levels.clear();
            Verbatim = StartsBlockScalar(Content);
            Output.push(OutputLine::Plain(Content.to_string()));
            continue;
        }
        let Formatted = Place(&Levels, Indent, Options.IndentSize);
        let Text = format!("{}{Content}", " ".repeat(Formatted));
        if Content.starts_with('#') {
            Output.push(OutputLine::Plain(Text));
            continue;
        }
        while Levels.last().map_or(false, |(Original, _)| *Original > Indent) {
            Levels.pop();
        }
        if Levels.last().map_or(true, |(Original, _)| *Original != Indent) {
            Levels.push((Indent, Formatted));
        }
        let mut Rest = Content;
        let mut Column = Indent;
        let mut Target = Formatted;
        let mut Dash = None;
        while let Some(After) = Rest.strip_prefix("- ") {
            let Following = After.trim_start_matches(' ');
            if Following.is_empty() {
                break;
            }
            let Step = Rest.len() - Following.len();
            Dash = Some((Column, Target));
            Column += Step;
            Target += Step;
            Levels.push((Column, Target));
            Rest = Following;
        }
        let mut EndsProtected = false;
        if StartsBlockScalar(Rest) {
            let Bare = Rest.starts_with('|') || Rest.starts_with('>');
            let (Parent, Placed) = if Bare {
                Dash.or_else(|| Levels.iter().rev().nth(1).copied()).unwrap_or((0, 0))
            } else {
                (Column, Target)
            };
            Scalar = Some(Region { Parent, Formatted: Placed, Quote: None });
        } else if let Some(Quote) = OpensQuote(Rest) {
            Scalar = Some(Region { Parent: Column, Formatted: Target, Quote: Some(Quote) });
            EndsProtected = true;
        }
        Output.push(OutputLine { Text, EndsProtected, ..OutputLine::default() });
    }
    Output
}
