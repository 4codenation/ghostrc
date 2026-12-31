use crate::Lexing::Scanner::{Scan, SyntaxRules};
use crate::Pipeline::Finalize::OutputLine;

pub fn Format(Source: &str, Rules: &SyntaxRules) -> Vec<OutputLine> {
    Scan(Source, Rules)
        .into_iter()
        .map(|Line| OutputLine {
            Text: Line.Characters.iter().collect(),
            StartsProtected: Line.StartsInText,
            EndsProtected: Line.EndsInText,
            ..OutputLine::default()
        })
        .collect()
}
