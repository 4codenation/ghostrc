use crate::Configuration::Options::FormatOptions;
use crate::Pipeline::Finalize::OutputLine;

fn OpeningFence(Trimmed: &str) -> Option<String> {
    let First = Trimmed.chars().next().filter(|Character| matches!(Character, '`' | '~'))?;
    let Count = Trimmed.chars().take_while(|Character| *Character == First).count();
    if Count < 3 || (First == '`' && Trimmed[Count..].contains('`')) {
        return None;
    }
    Some(First.to_string().repeat(Count))
}

fn IsHeading(Trimmed: &str) -> bool {
    let Hashes = Trimmed.chars().take_while(|Character| *Character == '#').count();
    (1..=6).contains(&Hashes) && Trimmed[Hashes..].starts_with(' ')
}

fn ListMarkerLength(Body: &str) -> usize {
    if ["- ", "* ", "+ "].iter().any(|Marker| Body.starts_with(Marker)) {
        return 2;
    }
    let Digits = Body.chars().take_while(|Character| Character.is_ascii_digit()).count();
    if Digits > 0 && Body[Digits..].starts_with(". ") {
        Digits + 2
    } else {
        0
    }
}

fn StartsBlock(Word: &str) -> bool {
    Word.starts_with(|Character: char| matches!(Character, '-' | '+' | '*' | '#' | '>' | '='))
        || (Word.ends_with('.') && Word.trim_end_matches('.').chars().all(|Character| Character.is_ascii_digit()))
}

fn WrapProse(Line: &str, Options: &FormatOptions) -> Vec<String> {
    let Structural = Line.trim_start().starts_with(|Character: char| matches!(Character, '|' | '#' | '>' | '<' | '['));
    if !Options.WrapLongLines || Structural || Line.chars().count() <= Options.PrintWidth {
        return vec![Line.to_string()];
    }
    let Indentation = Line.len() - Line.trim_start().len();
    let Body = Line.trim_start();
    let Marker = ListMarkerLength(Body);
    let Hanging = " ".repeat(Indentation + Marker);
    let mut Pieces = Vec::new();
    let mut Current = Line[..Indentation + Marker].to_string();
    let mut Empty = true;
    for Word in Body[Marker..].split(' ') {
        let Fits = Current.chars().count() + 1 + Word.chars().count() <= Options.PrintWidth;
        if !Empty && !Fits && !Word.is_empty() && !StartsBlock(Word) {
            Pieces.push(std::mem::replace(&mut Current, Hanging.clone()));
            Empty = true;
        }
        if !Empty {
            Current.push(' ');
        }
        Current.push_str(Word);
        Empty = false;
    }
    Pieces.push(Current);
    Pieces
}

pub fn Format(Source: &str, Options: &FormatOptions) -> Vec<OutputLine> {
    let Lines: Vec<&str> = Source.strip_suffix('\n').unwrap_or(Source).split('\n').collect();
    let mut Output: Vec<OutputLine> = Vec::with_capacity(Lines.len());
    let mut Fence: Option<String> = None;
    let mut FrontMatter = Lines.first() == Some(&"---");
    let mut SeparateNext = false;
    for (Index, Raw) in Lines.iter().copied().enumerate() {
        let Trimmed = Raw.trim();
        if FrontMatter {
            Output.push(OutputLine::Protected(Raw.to_string()));
            if Index > 0 && Trimmed == "---" {
                FrontMatter = false;
            }
            continue;
        }
        if let Some(Marker) = &Fence {
            let Closes = Trimmed.starts_with(Marker.as_str()) && Trimmed.chars().all(|Character| Marker.starts_with(Character));
            Output.push(OutputLine::Protected(Raw.to_string()));
            if Closes {
                Fence = None;
            }
            continue;
        }
        if Trimmed.is_empty() {
            Output.push(OutputLine::default());
            SeparateNext = false;
            continue;
        }
        if SeparateNext {
            Output.push(OutputLine::default());
            SeparateNext = false;
        }
        if let Some(Marker) = OpeningFence(Trimmed) {
            Output.push(OutputLine::Protected(Raw.to_string()));
            Fence = Some(Marker);
            continue;
        }
        if Raw.starts_with("    ") || Raw.starts_with('\t') {
            Output.push(OutputLine::Protected(Raw.to_string()));
            continue;
        }
        if Options.BlankLineAroundHeadings && IsHeading(Trimmed) {
            Output.push(OutputLine::default());
            Output.push(OutputLine::Plain(Raw.trim_end().to_string()));
            SeparateNext = true;
            continue;
        }
        let HardBreak = Raw.ends_with("  ") && Lines.get(Index + 1).map_or(false, |Following| !Following.trim().is_empty());
        let mut Pieces = WrapProse(Raw.trim_end(), Options);
        if HardBreak {
            if let Some(Last) = Pieces.last_mut() {
                Last.push_str("  ");
            }
        }
        let Total = Pieces.len();
        for (Order, Piece) in Pieces.into_iter().enumerate() {
            Output.push(OutputLine { Text: Piece, EndsProtected: HardBreak && Order + 1 == Total, ..OutputLine::default() });
        }
    }
    Output
}
