use crate::Configuration::LanguageProfile;
use crate::Lexer::{CharacterKind, SourceLine, SyntaxRules};

pub struct FormatOptions {
    pub IndentSize: usize,
    pub TabWidth: usize,
    pub UseTabs: bool,
    pub PrintWidth: usize,
    pub WrapLongLines: bool,
    pub TrimTrailingWhitespace: bool,
    pub InsertFinalNewline: bool,
    pub EndOfLine: String,
    pub MaxBlankLines: usize,
    pub TrimBlankLinesInBlocks: bool,
    pub BraceStyle: String,
    pub IndentCaseLabels: bool,
    pub SpaceAfterComma: bool,
    pub SpaceAfterKeyword: bool,
    pub SpaceBeforeBrace: String,
    pub SpaceAfterColon: String,
    pub BlankLineAroundHeadings: bool,
}

impl FormatOptions {
    pub fn FromProfile(Profile: &LanguageProfile) -> FormatOptions {
        FormatOptions {
            IndentSize: Profile.Number("IndentSize").clamp(1, 16),
            TabWidth: Profile.Number("TabWidth").clamp(1, 16),
            UseTabs: Profile.Flag("UseTabs"),
            PrintWidth: Profile.Number("PrintWidth").max(20),
            WrapLongLines: Profile.Flag("WrapLongLines"),
            TrimTrailingWhitespace: Profile.Flag("TrimTrailingWhitespace"),
            InsertFinalNewline: Profile.Flag("InsertFinalNewline"),
            EndOfLine: Profile.Text("EndOfLine"),
            MaxBlankLines: Profile.Number("MaxBlankLines"),
            TrimBlankLinesInBlocks: Profile.Flag("TrimBlankLinesInBlocks"),
            BraceStyle: Profile.Text("BraceStyle"),
            IndentCaseLabels: Profile.Flag("IndentCaseLabels"),
            SpaceAfterComma: Profile.Flag("SpaceAfterComma"),
            SpaceAfterKeyword: Profile.Flag("SpaceAfterKeyword"),
            SpaceBeforeBrace: Profile.Text("SpaceBeforeBrace"),
            SpaceAfterColon: Profile.Text("SpaceAfterColon"),
            BlankLineAroundHeadings: Profile.Flag("BlankLineAroundHeadings"),
        }
    }
}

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

pub fn IsIdentifier(Character: char) -> bool {
    Character.is_alphanumeric() || Character == '_'
}

pub fn FirstWord(Text: &str) -> &str {
    let End = Text.find(|Character: char| !IsIdentifier(Character)).unwrap_or(Text.len());
    &Text[..End]
}

pub fn ContainsWord(Text: &str, Word: &str) -> bool {
    Text.split(|Character: char| !IsIdentifier(Character)).any(|Part| Part == Word)
}

fn WordBefore(Characters: &[char], End: usize) -> (usize, String) {
    let mut Start = End;
    while Start > 0 && IsIdentifier(Characters[Start - 1]) {
        Start -= 1;
    }
    (Start, Characters[Start..End].iter().collect())
}

pub fn IndentLevel(Level: usize, Options: &FormatOptions) -> String {
    if Options.UseTabs {
        "\t".repeat(Level)
    } else {
        " ".repeat(Level * Options.IndentSize)
    }
}

pub fn IndentColumns(Columns: usize, Options: &FormatOptions) -> String {
    if Options.UseTabs {
        "\t".repeat(Columns / Options.TabWidth) + &" ".repeat(Columns % Options.TabWidth)
    } else {
        " ".repeat(Columns)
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

pub fn DisplayWidth(Text: &str, TabWidth: usize) -> usize {
    Text.chars().map(|Character| if Character == '\t' { TabWidth } else { 1 }).sum()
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

struct LineFacts {
    HasAddress: bool,
    FirstColon: Option<usize>,
    Declaration: bool,
}

impl LineFacts {
    fn From(Line: &SourceLine, View: &str) -> LineFacts {
        let Property = View.starts_with(|Character: char| IsIdentifier(Character) || Character == '-' || Character == '$');
        LineFacts {
            HasAddress: View.contains("url("),
            FirstColon: Line.Characters.iter().position(|Character| *Character == ':'),
            Declaration: Property && View.ends_with(';'),
        }
    }
}

fn NeedsSpaceBefore(Line: &SourceLine, Index: usize, Facts: &LineFacts, Options: &FormatOptions) -> bool {
    let Current = Line.Characters[Index];
    let Before = Line.Characters[Index - 1];
    if Current.is_whitespace() || Before.is_whitespace() || Line.Kinds[Index - 1] != CharacterKind::Code {
        return false;
    }
    let CurrentIsCode = Line.Kinds[Index] == CharacterKind::Code;
    if Before == ',' {
        let Repetition = matches!(Current, '*' | '+' | '?') && Index >= 2 && Line.Characters[Index - 2] == ')';
        return Options.SpaceAfterComma && !Facts.HasAddress && !Repetition && !matches!(Current, ')' | ']' | '}' | ',' | '>');
    }
    if Before == ':' {
        if Current == ':' {
            return false;
        }
        if Options.SpaceAfterColon == "Always" {
            return true;
        }
        return Options.SpaceAfterColon == "Declarations" && Facts.Declaration && Facts.FirstColon == Some(Index - 1);
    }
    if Options.SpaceAfterKeyword && CurrentIsCode && Current == '(' {
        let (Start, Word) = WordBefore(&Line.Characters, Index);
        let Member = Start > 0 && matches!(Line.Characters[Start - 1], '.' | '#' | '$' | '@');
        return !Member && matches!(Word.as_str(), "if" | "for" | "while" | "switch" | "catch");
    }
    if CurrentIsCode && Current == '{' {
        if Options.SpaceBeforeBrace == "Always" {
            return !matches!(Before, '#' | '{' | '(');
        }
        if Options.SpaceBeforeBrace == "Keywords" {
            let (_, Word) = WordBefore(&Line.Characters, Index);
            return Before == ')' || matches!(Word.as_str(), "else" | "try" | "do" | "finally");
        }
    }
    false
}

pub fn ApplySpacing(Line: &mut SourceLine, Options: &FormatOptions, Rules: &SyntaxRules) {
    let View = CodeView(Line);
    if Rules.Preprocessor && View.starts_with('#') {
        return;
    }
    let Facts = LineFacts::From(Line, &View);
    let Start = Line.Characters.iter().position(|Character| !Character.is_whitespace()).unwrap_or(Line.Characters.len());
    let mut Characters = Vec::with_capacity(Line.Characters.len());
    let mut Kinds = Vec::with_capacity(Line.Kinds.len());
    for Index in 0..Line.Characters.len() {
        if Index > Start && NeedsSpaceBefore(Line, Index, &Facts, Options) {
            Characters.push(' ');
            Kinds.push(CharacterKind::Code);
        }
        Characters.push(Line.Characters[Index]);
        Kinds.push(Line.Kinds[Index]);
    }
    Line.Characters = Characters;
    Line.Kinds = Kinds;
}

pub fn SplitLongLine(Line: SourceLine, IndentWidth: usize, Options: &FormatOptions) -> Vec<SourceLine> {
    let Start = Line.Characters.iter().position(|Character| !Character.is_whitespace()).unwrap_or(0);
    let Length = Line.Characters.len();
    if Line.StartsInText || Line.EndsInText || Line.StartsInComment || IndentWidth + Length - Start <= Options.PrintWidth {
        return vec![Line];
    }
    let mut Breaks = Vec::new();
    let mut Depth = 0usize;
    for Index in Start..Length {
        if Line.Kinds[Index] != CharacterKind::Code {
            continue;
        }
        let Character = Line.Characters[Index];
        match Character {
            '(' | '[' | '{' => Depth += 1,
            ')' | ']' | '}' => Depth = Depth.saturating_sub(1),
            _ => {}
        }
        let SpaceFollows = Line.Characters.get(Index + 1).map_or(false, |Next| Next.is_whitespace());
        let Operator = Index > 0 && matches!(Character, '&' | '|') && Line.Characters[Index - 1] == Character;
        if SpaceFollows && ((Character == ',' && Depth > 0) || Operator) {
            Breaks.push(Index + 1);
        }
    }
    let Available = Options.PrintWidth.saturating_sub(IndentWidth + Options.IndentSize).max(1);
    let mut Cuts = Vec::new();
    let mut From = Start;
    while Length - From > Available {
        let Origin = From;
        let Fitting = Breaks.iter().copied().filter(|Break| *Break > Origin && *Break - Origin <= Available).last();
        let Chosen = Fitting.or_else(|| Breaks.iter().copied().find(|Break| *Break > Origin));
        let Some(Cut) = Chosen else { break };
        Cuts.push(Cut);
        From = Cut;
        while From < Length && Line.Characters[From].is_whitespace() {
            From += 1;
        }
    }
    if Cuts.is_empty() {
        return vec![Line];
    }
    let Padding = LeadingColumns(&Line.Characters, Options.TabWidth) + Options.IndentSize;
    Cuts.push(Length);
    let Total = Cuts.len();
    let mut Segments = Vec::with_capacity(Total);
    let mut Begin = 0;
    for (Order, Cut) in Cuts.into_iter().enumerate() {
        let mut Characters = Vec::new();
        let mut Kinds = Vec::new();
        if Order > 0 {
            while Begin < Cut && Line.Characters[Begin].is_whitespace() {
                Begin += 1;
            }
            Characters.resize(Padding, ' ');
            Kinds.resize(Padding, CharacterKind::Code);
        }
        Characters.extend_from_slice(&Line.Characters[Begin..Cut]);
        Kinds.extend_from_slice(&Line.Kinds[Begin..Cut]);
        Segments.push(SourceLine {
            Characters,
            Kinds,
            StartsInText: false,
            StartsInComment: false,
            EndsInText: false,
            EndsInComment: Order + 1 == Total && Line.EndsInComment,
        });
        Begin = Cut;
    }
    Segments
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
            let Count = if Suppressed { 0 } else { Blanks.min(Options.MaxBlankLines) };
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
