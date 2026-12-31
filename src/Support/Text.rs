use crate::Configuration::Options::FormatOptions;
use crate::Lexing::Scanner::{CharacterKind, SourceLine};

pub fn IsIdentifier(Character: char) -> bool {
    Character.is_alphanumeric() || Character == '_'
}

pub fn FirstWord(Text: &str) -> &str {
    let End = Text.find(|Character: char| !IsIdentifier(Character)).unwrap_or(Text.len());
    &Text[..End]
}

pub fn IndentLevel(Level: usize, Options: &FormatOptions) -> String {
    if Options.UseTabs {
        "\t".repeat(Level)
    } else {
        " ".repeat(Level * Options.IndentSize)
    }
}

pub fn LeadingColumns(Characters: &[char], TabWidth: usize) -> usize {
    let mut Columns = 0;
    for Character in Characters {
        match Character {
            ' ' => Columns += 1,
            '\t' => Columns += TabWidth - Columns % TabWidth,
            _ => break,
        }
    }
    Columns
}

pub fn CodeView(Line: &SourceLine) -> String {
    let View: String = Line
        .Characters
        .iter()
        .zip(Line.Kinds.iter())
        .map(|(Character, Kind)| match Kind {
            CharacterKind::Code => *Character,
            CharacterKind::Text => '"',
            CharacterKind::Comment => ' ',
        })
        .collect();
    View.trim().to_string()
}

pub fn MatchesGlob(Pattern: &str, Text: &str) -> bool {
    let Wanted: Vec<char> = Pattern.chars().collect();
    let Given: Vec<char> = Text.chars().collect();
    let mut PatternIndex = 0;
    let mut TextIndex = 0;
    let mut Star: Option<(usize, usize)> = None;
    while TextIndex < Given.len() {
        if PatternIndex < Wanted.len() && Wanted[PatternIndex] == '*' {
            Star = Some((PatternIndex, TextIndex));
            PatternIndex += 1;
        } else if PatternIndex < Wanted.len() && (Wanted[PatternIndex] == '?' || Wanted[PatternIndex] == Given[TextIndex]) {
            PatternIndex += 1;
            TextIndex += 1;
        } else if let Some((StarIndex, Resume)) = Star {
            PatternIndex = StarIndex + 1;
            TextIndex = Resume + 1;
            Star = Some((StarIndex, Resume + 1));
        } else {
            return false;
        }
    }
    Wanted[PatternIndex..].iter().all(|Character| *Character == '*')
}
