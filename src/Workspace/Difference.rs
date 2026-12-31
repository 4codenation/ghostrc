const Context: usize = 3;
const MaximumCells: usize = 4_000_000;

fn Changes<'a>(Before: &[&'a str], After: &[&'a str]) -> Vec<(char, &'a str)> {
    let Prefix = Before.iter().zip(After.iter()).take_while(|(Left, Right)| Left == Right).count();
    let Limit = Before.len().min(After.len()) - Prefix;
    let Suffix = Before.iter().rev().zip(After.iter().rev()).take(Limit).take_while(|(Left, Right)| Left == Right).count();
    let Removed = &Before[Prefix..Before.len() - Suffix];
    let Added = &After[Prefix..After.len() - Suffix];
    let mut Result: Vec<(char, &'a str)> = Before[..Prefix].iter().map(|Line| (' ', *Line)).collect();
    if Removed.len().saturating_mul(Added.len()) <= MaximumCells {
        let Width = Added.len() + 1;
        let mut Table = vec![0u32; (Removed.len() + 1) * Width];
        for Row in (0..Removed.len()).rev() {
            for Column in (0..Added.len()).rev() {
                Table[Row * Width + Column] = if Removed[Row] == Added[Column] {
                    Table[(Row + 1) * Width + Column + 1] + 1
                } else {
                    Table[(Row + 1) * Width + Column].max(Table[Row * Width + Column + 1])
                };
            }
        }
        let mut Row = 0;
        let mut Column = 0;
        while Row < Removed.len() && Column < Added.len() {
            if Removed[Row] == Added[Column] {
                Result.push((' ', Removed[Row]));
                Row += 1;
                Column += 1;
            } else if Table[(Row + 1) * Width + Column] >= Table[Row * Width + Column + 1] {
                Result.push(('-', Removed[Row]));
                Row += 1;
            } else {
                Result.push(('+', Added[Column]));
                Column += 1;
            }
        }
        Result.extend(Removed[Row..].iter().map(|Line| ('-', *Line)));
        Result.extend(Added[Column..].iter().map(|Line| ('+', *Line)));
    } else {
        Result.extend(Removed.iter().map(|Line| ('-', *Line)));
        Result.extend(Added.iter().map(|Line| ('+', *Line)));
    }
    Result.extend(Before[Before.len() - Suffix..].iter().map(|Line| (' ', *Line)));
    Result
}

pub fn Describe(Original: &str, Formatted: &str, Name: &str) -> String {
    let Before: Vec<&str> = Original.lines().collect();
    let After: Vec<&str> = Formatted.lines().collect();
    let Operations = Changes(&Before, &After);
    let mut Report = format!("--- {Name}\n+++ {Name} (Formatted)\n");
    let mut Index = 0;
    let mut OldLine = 1;
    let mut NewLine = 1;
    while Index < Operations.len() {
        if Operations[Index].0 == ' ' {
            Index += 1;
            OldLine += 1;
            NewLine += 1;
            continue;
        }
        let Start = Index.saturating_sub(Context);
        let mut End = Index;
        let mut Quiet = 0;
        while End < Operations.len() && Quiet <= Context * 2 {
            if Operations[End].0 == ' ' {
                Quiet += 1;
            } else {
                Quiet = 0;
            }
            End += 1;
        }
        End -= Quiet.saturating_sub(Context);
        let Hunk = &Operations[Start..End];
        let OldCount = Hunk.iter().filter(|(Mark, _)| *Mark != '+').count();
        let NewCount = Hunk.iter().filter(|(Mark, _)| *Mark != '-').count();
        let Leading = Index - Start;
        Report.push_str(&format!("@@ -{},{OldCount} +{},{NewCount} @@\n", OldLine - Leading, NewLine - Leading));
        for (Mark, Line) in Hunk {
            Report.push(*Mark);
            Report.push_str(Line);
            Report.push('\n');
        }
        for (Mark, _) in &Operations[Index..End] {
            if *Mark != '+' {
                OldLine += 1;
            }
            if *Mark != '-' {
                NewLine += 1;
            }
        }
        Index = End;
    }
    Report
}
