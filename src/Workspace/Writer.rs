use std::fs;
use std::path::{Component, Path, PathBuf};

pub fn WriteAtomically(Location: &Path, Content: &str) -> std::io::Result<()> {
    let Target: PathBuf = fs::canonicalize(Location)?;
    let mut Name = Target.file_name().map(|Value| Value.to_os_string()).unwrap_or_default();
    Name.push(".GhostFormatterTemporary");
    let Temporary = Target.with_file_name(Name);
    let Permissions = fs::metadata(&Target)?.permissions();
    let Replaced = fs::write(&Temporary, Content)
        .and_then(|_| fs::set_permissions(&Temporary, Permissions))
        .and_then(|_| fs::rename(&Temporary, &Target));
    if Replaced.is_err() {
        fs::remove_file(&Temporary).ok();
    }
    Replaced
}

pub fn Backup(Location: &Path) -> std::io::Result<()> {
    let mut Name = Location.file_name().map(|Value| Value.to_os_string()).unwrap_or_default();
    Name.push(".Backup");
    fs::copy(Location, Location.with_file_name(Name)).map(|_| ())
}

pub fn CopyDestination(Location: &Path, Directory: &Path) -> PathBuf {
    let Current = std::env::current_dir().and_then(fs::canonicalize).unwrap_or_default();
    let Absolute = fs::canonicalize(Location).unwrap_or_else(|_| Location.to_path_buf());
    let Relative = Absolute.strip_prefix(&Current).map(Path::to_path_buf).unwrap_or_else(|_| Location.to_path_buf());
    let mut Destination = Directory.to_path_buf();
    for Part in Relative.components() {
        match Part {
            Component::Normal(Name) => Destination.push(Name),
            Component::ParentDir => Destination.push("ParentDirectory"),
            _ => {}
        }
    }
    Destination
}

pub fn WriteCopy(Destination: &Path, Content: &str) -> std::io::Result<()> {
    if let Some(Parent) = Destination.parent() {
        fs::create_dir_all(Parent)?;
    }
    fs::write(Destination, Content)
}
