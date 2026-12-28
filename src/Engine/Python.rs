use crate::Layout::{ApplySpacing, CodeView, DisplayWidth, FormatOptions, IndentColumns, IndentLevel, LeadingColumns, OutputLine, SplitLongLine};
use crate::Lexer::{CharacterKind, Scan, SyntaxRules};

const PythonTabStop: usize = 8;

fn LevelFor(Widths: &[usize], Width: usize) -> usize {
    if Widths.last().map_or(false, |Last| Width > *Last) {
        Widths.len()
    } else {
        Widths.iter().rposition(|Known| *Known <= Width).unwrap_or(0)
    }
}

pub fn Format(Source: &str, Options: &FormatOptions, Rules: &SyntaxRules) -> Vec<OutputLine> {
    let mut Lines = Scan(Source, Rules);
    for Line in Lines.iter_mut() {
        ApplySpacing(Line, Options, Rules);
    }
    if Options.WrapLongLines {
        Lines = Lines
            .into_iter()
            .flat_map(|Line| {
                let IndentWidth = LeadingColumns(&Line.Characters, PythonTabStop);
                SplitLongLine(Line, IndentWidth, Options)
            })
            .collect();
    }
    let mut Widths = vec![0usize];
    let mut Depth = 0usize;
    let mut Continued = false;
    let mut Delta = 0isize;
    let mut Output = Vec::with_capacity(Lines.len());
    for Line in Lines {
        let View = CodeView(&Line);
        let Raw: String = Line.Characters.iter().collect();
        let Content = Raw.trim_start();
        let Original = LeadingColumns(&Line.Characters, PythonTabStop);
        let Indent = if Line.StartsInText {
            None
        } else if Content.is_empty() {
            Some(String::new())
        } else if Depth > 0 || Continued {
            Some(IndentColumns((Original as isize + Delta).max(0) as usize, Options))
        } else if View.is_empty() {
            Some(IndentLevel(LevelFor(&Widths, Original), Options))
        } else {
            while Widths.last().map_or(false, |Last| Original < *Last) {
                Widths.pop();
            }
            if Widths.last().map_or(false, |Last| Original > *Last) {
                Widths.push(Original);
            }
            let Placed = IndentLevel(Widths.len() - 1, Options);
            Delta = DisplayWidth(&Placed, Options.TabWidth) as isize - Original as isize;
            Some(Placed)
        };
        for (Character, Kind) in Line.Characters.iter().zip(Line.Kinds.iter()) {
            if *Kind == CharacterKind::Code {
                match Character {
                    '(' | '[' | '{' => Depth += 1,
                    ')' | ']' | '}' => Depth = Depth.saturating_sub(1),
                    _ => {}
                }
            }
        }
        Continued = View.ends_with('\\');
        let Text = match Indent {
            Some(Indent) if !Content.is_empty() => format!("{Indent}{Content}"),
            Some(_) => String::new(),
            None => Raw.clone(),
        };
        Output.push(OutputLine { Text, StartsProtected: Line.StartsInText, EndsProtected: Line.EndsInText, ..OutputLine::default() });
    }
    Output
}
