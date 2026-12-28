use crate::Layout::{
    ApplySpacing, CodeView, ContainsWord, DisplayWidth, FirstWord, FormatOptions, IndentColumns, IndentLevel, IsIdentifier, LeadingColumns, OutputLine,
    SplitLongLine,
};
use crate::Lexer::{CharacterKind, Scan, SourceLine, SyntaxRules};

#[derive(Clone)]
struct Frame {
    Opener: char,
    Level: usize,
    IsSwitch: bool,
    InCase: bool,
    TagContent: bool,
}

impl Frame {
    fn New(Opener: char, Level: usize, IsSwitch: bool) -> Frame {
        Frame { Opener, Level, IsSwitch, InCase: false, TagContent: false }
    }
}

pub fn Format(Source: &str, Options: &FormatOptions, Rules: &SyntaxRules, BaseLevel: usize) -> Vec<OutputLine> {
    let mut Lines = Scan(Source, Rules);
    let HasMarkup = Rules.Markup
        && Lines.iter().any(|Line| {
            let View = CodeView(Line);
            View.contains("</") || View.contains("/>")
        });
    if !HasMarkup {
        for Line in Lines.iter_mut() {
            ApplySpacing(Line, Options, Rules);
        }
    }
    if Options.BraceStyle == "Attach" {
        Lines = AttachBraces(Lines, Rules);
    }
    let mut Indents = ComputeIndents(&Lines, Options, Rules, HasMarkup);
    if Options.WrapLongLines && !HasMarkup {
        let (Wrapped, Changed) = WrapLines(Lines, &Indents, Options, Rules);
        Lines = Wrapped;
        if Changed {
            Indents = ComputeIndents(&Lines, Options, Rules, HasMarkup);
        }
    }
    Render(Lines, Indents, Options, BaseLevel)
}

fn ShouldJoin(Previous: &SourceLine, Line: &SourceLine, Rules: &SyntaxRules) -> bool {
    if Line.StartsInText || Line.StartsInComment || Previous.EndsInText || Previous.EndsInComment {
        return false;
    }
    let LastKind = Previous.Characters.iter().zip(Previous.Kinds.iter()).rev().find(|(Character, _)| !Character.is_whitespace()).map(|(_, Kind)| *Kind);
    if LastKind != Some(CharacterKind::Code) {
        return false;
    }
    let Before = CodeView(Previous);
    if Rules.Preprocessor && Before.starts_with('#') {
        return false;
    }
    let View = CodeView(Line);
    if View == "{" {
        let Eligible = Before.ends_with(|Character: char| IsIdentifier(Character) || matches!(Character, ')' | ']' | '=' | ':' | '>'));
        return Eligible && !Before.ends_with("return");
    }
    matches!(FirstWord(&View), "else" | "catch" | "finally") && Before == "}"
}

fn AttachBraces(Lines: Vec<SourceLine>, Rules: &SyntaxRules) -> Vec<SourceLine> {
    let mut Joined: Vec<SourceLine> = Vec::with_capacity(Lines.len());
    for Line in Lines {
        let Attach = Joined.last().map_or(false, |Previous| ShouldJoin(Previous, &Line, Rules));
        if Attach {
            if let Some(Previous) = Joined.last_mut() {
                while Previous.Characters.last().map_or(false, |Character| Character.is_whitespace()) {
                    Previous.Characters.pop();
                    Previous.Kinds.pop();
                }
                Previous.Characters.push(' ');
                Previous.Kinds.push(CharacterKind::Code);
                let Start = Line.Characters.iter().position(|Character| !Character.is_whitespace()).unwrap_or(0);
                Previous.Characters.extend_from_slice(&Line.Characters[Start..]);
                Previous.Kinds.extend_from_slice(&Line.Kinds[Start..]);
                Previous.EndsInText = Line.EndsInText;
                Previous.EndsInComment = Line.EndsInComment;
                continue;
            }
        }
        Joined.push(Line);
    }
    Joined
}

fn PopMatching(Stack: &mut Vec<Frame>, Closer: char) -> Option<Frame> {
    let Opener = match Closer {
        ')' => '(',
        ']' => '[',
        _ => '{',
    };
    for Position in (0..Stack.len()).rev() {
        if Stack[Position].Opener == Opener {
            let Found = Stack[Position].clone();
            Stack.truncate(Position);
            return Some(Found);
        }
        if Stack[Position].Opener == '<' {
            break;
        }
    }
    None
}

fn PopTag(Stack: &mut Vec<Frame>) -> Option<usize> {
    let Position = Stack.iter().rposition(|Entry| Entry.Opener == '<')?;
    let Level = Stack[Position].Level;
    Stack.truncate(Position);
    Some(Level)
}

fn SkipPast(Line: &SourceLine, Start: usize, Target: char) -> usize {
    Line.Characters.iter().skip(Start).position(|Character| *Character == Target).map_or(Line.Characters.len(), |Offset| Start + Offset + 1)
}

fn CloseLeading(Line: &SourceLine, Stack: &mut Vec<Frame>, HasMarkup: bool) -> (Option<usize>, usize) {
    let mut Index = 0;
    let mut Closed = None;
    while Index < Line.Characters.len() {
        let Character = Line.Characters[Index];
        if Character.is_whitespace() {
            Index += 1;
            continue;
        }
        if Line.Kinds[Index] != CharacterKind::Code {
            break;
        }
        if matches!(Character, ')' | ']' | '}') {
            if let Some(Popped) = PopMatching(Stack, Character) {
                Closed = Some(Popped.Level);
            }
            Index += 1;
            continue;
        }
        if HasMarkup {
            let Next = Line.Characters.get(Index + 1).copied();
            let Opening = Stack.last().filter(|Top| Top.Opener == '<' && !Top.TagContent).map(|Top| Top.Level);
            if Character == '<' && Next == Some('/') {
                Closed = PopTag(Stack).or(Closed);
                Index = SkipPast(Line, Index, '>');
            } else if let Some(Level) = Opening {
                if Character == '/' && Next == Some('>') {
                    Stack.pop();
                    Closed = Some(Level);
                    Index += 2;
                } else if Character == '>' {
                    if let Some(Top) = Stack.last_mut() {
                        Top.TagContent = true;
                    }
                    Closed = Some(Level);
                    Index += 1;
                }
            }
        }
        break;
    }
    (Closed, Index)
}

fn IsBracelessControl(Previous: &str) -> bool {
    let Header = Previous.trim_start_matches('}').trim_start();
    Header == "else" || (matches!(FirstWord(Header), "if" | "for" | "while" | "else") && Header.ends_with(')'))
}

fn IsContinuation(View: &str, Previous: &str) -> bool {
    if View.is_empty() || View.starts_with('{') || Previous.is_empty() || Previous.ends_with(|Character: char| matches!(Character, ';' | '{' | ',')) {
        return false;
    }
    let Leading = [".", "?.", "&&", "||", "? ", ": ", "+ ", "- ", "| "].iter().any(|Prefix| View.starts_with(Prefix)) && !View.starts_with("..");
    let Trailing = ["=", "=>", "&&", "||", "+", "-", "?"].iter().any(|Suffix| Previous.ends_with(Suffix))
        && !Previous.ends_with("++")
        && !Previous.ends_with("--");
    Leading || Trailing || IsBracelessControl(Previous)
}

fn PlaceLine(Stack: &mut [Frame], View: &str, Previous: &str, Options: &FormatOptions, Rules: &SyntaxRules) -> usize {
    let Base = Stack.last().map_or(0, |Top| Top.Level + 1);
    if let Some(Top) = Stack.last_mut() {
        if Top.IsSwitch {
            let Word = FirstWord(View);
            if Word == "case" || (Word == "default" && View[Word.len()..].trim_start().starts_with(':')) {
                Top.InCase = true;
                return if Options.IndentCaseLabels { Base } else { Base.saturating_sub(1) };
            }
            if Top.InCase {
                return if Options.IndentCaseLabels { Base + 1 } else { Base };
            }
        }
    }
    if matches!(View, "public:" | "private:" | "protected:") {
        return Base.saturating_sub(1);
    }
    let InsideBlock = Stack.last().map_or(true, |Top| Top.Opener == '{');
    if Rules.ContinuationIndent && InsideBlock && IsContinuation(View, Previous) {
        return Base + 1;
    }
    Base
}

fn OpensTag(Line: &SourceLine, Index: usize, Stack: &[Frame]) -> bool {
    let Next = Line.Characters.get(Index + 1).copied().unwrap_or(' ');
    if !(Next.is_alphabetic() || Next == '>') {
        return false;
    }
    if Stack.last().map_or(false, |Top| Top.Opener == '<' && Top.TagContent) {
        return true;
    }
    let Following: String = Line.Characters[Index + 1..].iter().collect();
    let AfterName = Following.trim_start_matches(|Character: char| IsIdentifier(Character) || matches!(Character, '.' | '-' | ':'));
    let Generic = AfterName.starts_with(',') || AfterName.split('>').next().map_or(false, |Head| Head.contains(" extends "));
    if Generic {
        return false;
    }
    let Written: String = Line.Characters[..Index].iter().collect();
    let Before = Written.trim_end();
    Before.is_empty() || Before.ends_with("return") || Before.ends_with(|Character: char| "({[=,:?&|>;".contains(Character))
}

fn ScanBrackets(Line: &SourceLine, Start: usize, Level: usize, Stack: &mut Vec<Frame>, View: &str, Previous: &str, HasMarkup: bool) {
    let mut Index = Start;
    while Index < Line.Characters.len() {
        if Line.Kinds[Index] == CharacterKind::Code {
            match Line.Characters[Index] {
                Opener @ ('(' | '[' | '{') => {
                    let IsSwitch = Opener == '{' && (ContainsWord(View, "switch") || (View == "{" && ContainsWord(Previous, "switch")));
                    Stack.push(Frame::New(Opener, Level, IsSwitch));
                }
                Closer @ (')' | ']' | '}') => {
                    PopMatching(Stack, Closer);
                }
                '<' if HasMarkup => {
                    if Line.Characters.get(Index + 1) == Some(&'/') {
                        PopTag(Stack);
                        Index = SkipPast(Line, Index, '>');
                        continue;
                    }
                    if OpensTag(Line, Index, Stack) {
                        Stack.push(Frame::New('<', Level, false));
                    }
                }
                '>' if HasMarkup => {
                    let Opening = Stack.last().map_or(false, |Top| Top.Opener == '<' && !Top.TagContent);
                    if Opening {
                        if Index > 0 && Line.Characters[Index - 1] == '/' {
                            Stack.pop();
                        } else if let Some(Top) = Stack.last_mut() {
                            Top.TagContent = true;
                        }
                    }
                }
                _ => {}
            }
        }
        Index += 1;
    }
}

fn TrackDirective(View: &str, Stack: &mut Vec<Frame>, Snapshots: &mut Vec<Vec<Frame>>) {
    match FirstWord(View.trim_start_matches('#').trim_start()) {
        "if" | "ifdef" | "ifndef" => Snapshots.push(Stack.clone()),
        "else" | "elif" => {
            if let Some(Snapshot) = Snapshots.last() {
                Stack.clone_from(Snapshot);
            }
        }
        "endif" => {
            Snapshots.pop();
        }
        _ => {}
    }
}

fn ComputeIndents(Lines: &[SourceLine], Options: &FormatOptions, Rules: &SyntaxRules, HasMarkup: bool) -> Vec<Option<String>> {
    let mut Stack: Vec<Frame> = Vec::new();
    let mut Snapshots: Vec<Vec<Frame>> = Vec::new();
    let mut Previous = String::new();
    let mut CommentAnchor = (0usize, 0usize);
    let mut InDirective = false;
    let mut Indents = Vec::with_capacity(Lines.len());
    for Line in Lines {
        let View = CodeView(Line);
        if InDirective {
            InDirective = View.ends_with('\\');
            Indents.push(None);
            continue;
        }
        if Rules.Preprocessor && !Line.StartsInText && !Line.StartsInComment && View.starts_with('#') {
            TrackDirective(&View, &mut Stack, &mut Snapshots);
            InDirective = View.ends_with('\\');
            Indents.push(Some(String::new()));
            continue;
        }
        let Original = LeadingColumns(&Line.Characters, Options.TabWidth);
        let Inherited = Stack.last().map_or(0, |Top| Top.Level + 1);
        let (Indent, Level, Resume) = if Line.StartsInText {
            (None, Inherited, 0)
        } else if Line.StartsInComment {
            let Star = Line.Characters.iter().find(|Character| !Character.is_whitespace()) == Some(&'*');
            let Columns = if Star { CommentAnchor.1 + 1 } else { (Original + CommentAnchor.1).saturating_sub(CommentAnchor.0) };
            (Some(IndentColumns(Columns, Options)), Inherited, 0)
        } else {
            let (Closed, Resume) = CloseLeading(Line, &mut Stack, HasMarkup);
            let Level = match Closed {
                Some(Level) => Level,
                None => PlaceLine(&mut Stack, &View, &Previous, Options, Rules),
            };
            (Some(IndentLevel(Level, Options)), Level, Resume)
        };
        ScanBrackets(Line, Resume, Level, &mut Stack, &View, &Previous, HasMarkup);
        if Line.EndsInComment && !Line.StartsInComment {
            let Columns = Indent.as_ref().map_or(Original, |Text| DisplayWidth(Text, Options.TabWidth));
            CommentAnchor = (Original, Columns);
        }
        if !View.is_empty() {
            Previous = View;
        }
        Indents.push(Indent);
    }
    Indents
}

fn WrapLines(Lines: Vec<SourceLine>, Indents: &[Option<String>], Options: &FormatOptions, Rules: &SyntaxRules) -> (Vec<SourceLine>, bool) {
    let mut Wrapped = Vec::with_capacity(Lines.len());
    let mut Changed = false;
    for (Line, Indent) in Lines.into_iter().zip(Indents) {
        match Indent {
            Some(Indent) if !(Rules.Preprocessor && CodeView(&Line).starts_with('#')) => {
                let Segments = SplitLongLine(Line, DisplayWidth(Indent, Options.TabWidth), Options);
                Changed |= Segments.len() > 1;
                Wrapped.extend(Segments);
            }
            _ => Wrapped.push(Line),
        }
    }
    (Wrapped, Changed)
}

fn Render(Lines: Vec<SourceLine>, Indents: Vec<Option<String>>, Options: &FormatOptions, BaseLevel: usize) -> Vec<OutputLine> {
    let Base = IndentLevel(BaseLevel, Options);
    Lines
        .into_iter()
        .zip(Indents)
        .map(|(Line, Indent)| {
            let View = CodeView(&Line);
            let Raw: String = Line.Characters.iter().collect();
            let Text = match Indent {
                Some(Indent) => {
                    let Content = Raw.trim_start();
                    if Content.is_empty() {
                        String::new()
                    } else {
                        format!("{Base}{Indent}{Content}")
                    }
                }
                None => Raw,
            };
            OutputLine {
                Text,
                StartsProtected: Line.StartsInText,
                EndsProtected: Line.EndsInText,
                OpensBlock: View.ends_with('{'),
                ClosesBlock: View.starts_with('}'),
            }
        })
        .collect()
}
