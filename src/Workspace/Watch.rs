use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::CommandLine::Arguments::Arguments;
use crate::Support::Logger;
use crate::Workspace::Discovery::{Discover, FileTask, Filters, Resolver};
use crate::Workspace::Processing::{Apply, ProcessAll, Summary};

const MinimumInterval: u64 = 100;

fn Modified(Location: &Path) -> Option<SystemTime> {
    fs::metadata(Location).and_then(|Details| Details.modified()).ok()
}

pub fn Watch(Parsed: &Arguments, Rules: &Filters, CopyDirectory: &Path, Interval: u64) -> Result<i32, String> {
    let mut Source = Resolver::New(Parsed);
    let mut Seen: HashMap<PathBuf, SystemTime> = HashMap::new();
    Logger::Information(&format!("Watching For Changes Every {} Milliseconds", Interval.max(MinimumInterval)));
    loop {
        let Found = Discover(Parsed, &mut Source, Rules);
        let Fresh: Vec<FileTask> = Found.Tasks.into_iter().filter(|Task| Modified(&Task.Location) != Seen.get(&Task.Location).copied()).collect();
        if !Fresh.is_empty() {
            let Outcomes = ProcessAll(&Fresh, Parsed.Jobs);
            let mut Totals = Summary::default();
            for (Task, Finished) in Fresh.iter().zip(Outcomes) {
                Apply(Parsed, CopyDirectory, Task, Finished, &mut Totals)?;
                if let Some(Time) = Modified(&Task.Location) {
                    Seen.insert(Task.Location.clone(), Time);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(Interval.max(MinimumInterval)));
    }
}
