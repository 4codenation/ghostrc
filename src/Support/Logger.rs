use std::sync::atomic::{AtomicBool, Ordering};

static VerboseEnabled: AtomicBool = AtomicBool::new(false);
static DebugEnabled: AtomicBool = AtomicBool::new(false);
static QuietEnabled: AtomicBool = AtomicBool::new(false);

pub fn Configure(Verbose: bool, Debug: bool, Quiet: bool) {
    VerboseEnabled.store(Verbose, Ordering::Relaxed);
    DebugEnabled.store(Debug, Ordering::Relaxed);
    QuietEnabled.store(Quiet, Ordering::Relaxed);
}

pub fn Information(Message: &str) {
    if !QuietEnabled.load(Ordering::Relaxed) {
        eprintln!("[INFO] {Message}");
    }
}

pub fn Warning(Message: &str) {
    eprintln!("[WARN] {Message}");
}

pub fn Error(Message: &str) {
    eprintln!("[ERROR] {Message}");
}

pub fn Debug(Message: &str) {
    if DebugEnabled.load(Ordering::Relaxed) {
        eprintln!("[DEBUG] {Message}");
    }
}

pub fn Verbose(Message: &str) {
    if VerboseEnabled.load(Ordering::Relaxed) {
        eprintln!("[VERBOSE] {Message}");
    }
}
