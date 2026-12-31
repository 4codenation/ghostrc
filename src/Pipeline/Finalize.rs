use crate::Configuration::Options::FormatOptions;

#[derive(Default)]
pub struct OutputLine {
    pub Text: String,
    pub StartsProtected: bool,
    pub EndsProtected: bool,
    pub OpensBlock: bool,
    pub ClosesBlock: bool,
}

impl OutputLine {
    pub fn Plain(Text: String) -> OutputLine {
        OutputLine { Text, ..OutputLine::default() }
    }

    pub fn Protected(Text: String) -> OutputLine {
        OutputLine { Text, StartsProtected: true, EndsProtected: true, ..OutputLine::default() }
    }

    fn IsBlank(&self) -> bool {
        !self.StartsProtected && !self.EndsProtected && self.Text.trim().is_empty()
    }
}

pub fn Finalize(Lines: Vec<OutputLine>, Options: &FormatOptions, HadFinalNewline: bool) -> String {
    let mut Kept: Vec<OutputLine> = Vec::with_capacity(Lines.len());
    let mut Blanks = 0usize;
    for mut Line in Lines {
        if Options.TrimTrailingWhitespace && !Line.EndsProtected {
            let Length = Line.Text.trim_end_matches(|Character: char| Character.is_ascii_whitespace()).len();
            Line.Text.truncate(Length);
        }
        if Line.IsBlank() {
            Blanks += 1;
            continue;
        }
        if let Some(Last) = Kept.last() {
            let Suppressed = Options.TrimBlankLinesInBlocks && (Last.OpensBlock || Line.ClosesBlock);
            let Count = if Suppressed {
                0
            } else {
                Blanks.min(Options.MaxBlankLines)
            };
            Kept.extend((0..Count).map(|_| OutputLine::default()));
        }
        Blanks = 0;
        Kept.push(Line);
    }
    let mut Output = Kept.into_iter().map(|Line| Line.Text).collect::<Vec<String>>().join("\n");
    if !Output.is_empty() && (Options.InsertFinalNewline || HadFinalNewline) {
        Output.push('\n');
    }
    Output
}
