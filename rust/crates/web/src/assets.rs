//! The names the site's own files are served under. Each carries a code made from the file's
//! contents, so that "keep this for a year and never ask again" is true rather than a hope: a
//! file that changes changes its name, and a name that has not changed cannot have changed its
//! file.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use sha2::{Digest, Sha256};

/// Where the site's own files are served from. Named here, where the addresses are made, rather
/// than spelled again wherever something has to know whether a request is for one.
pub const ASSETS_PATH: &str = "/assets/";

/// How many bytes of a file's SHA-256 its code is made of: eight characters once written, which
/// is short enough to read in an address and long enough that two versions of one file do not
/// share it.
const CODE_BYTES: usize = 4;

/// The site's files, each by the name a page asks for it by.
#[derive(Debug)]
pub struct Assets {
    /// The name each file is published under, carrying its code, by the name it has on disk.
    public_names: HashMap<String, String>,
}

impl Assets {
    /// The address of a file: "site.css" becomes "/assets/site.1a2b3c4d.css".
    ///
    /// # Panics
    ///
    /// Where there is no file of that name. A page names the files it is drawn with itself, so
    /// one that is not there is a mistake in the page and not something a reader sent, and there
    /// is no address to give it that would not leave the page quietly unstyled.
    #[must_use]
    pub fn url(&self, name: &str) -> String {
        let Some(public_name) = self.public_names.get(name) else {
            panic!("There is no asset named {name}.");
        };
        format!("{ASSETS_PATH}{public_name}")
    }
}

/// Reads the names of every file under `root`, the folders inside it included. A file in a
/// folder is named with the folder before it and a "/" between, whatever the machine puts
/// between them, since the name is part of an address.
///
/// # Errors
///
/// Where a folder cannot be listed, a file cannot be read, or a name is not text: the site
/// cannot be put together without its files, so there is nothing to carry on with.
pub fn read_assets(root: &Path) -> io::Result<Assets> {
    let mut files = Vec::new();
    files_under(root, "", &mut files)?;

    let mut public_names = HashMap::new();
    for (name, path) in files {
        let public_name = with_code(&name, &code_of(&path)?);
        public_names.insert(name, public_name);
    }
    Ok(Assets { public_names })
}

fn files_under(folder: &Path, prefix: &str, found: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        // A name that is not text is refused, since an address has to be text: made into the
        // nearest text there is, two such names could come out the same, and one file would
        // quietly be served as the other.
        let file_name = entry.file_name().into_string().map_err(|file_name| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "The name of {} in {} is not text.",
                    file_name.display(),
                    folder.display()
                ),
            )
        })?;
        let name = format!("{prefix}{file_name}");
        if entry.file_type()?.is_dir() {
            files_under(&entry.path(), &format!("{name}/"), found)?;
        } else {
            found.push((name, entry.path()));
        }
    }
    Ok(())
}

/// The name with the code put before its extension, so that what the file is can still be told
/// from its name. A name with no extension has the code at its end. A dot that begins a file's
/// name begins no extension, and a dot in a folder's name is not the file's.
fn with_code(name: &str, code: &str) -> String {
    let file = name.rfind('/').map_or(0, |slash| slash + 1);
    match name[file..].rfind('.') {
        Some(dot) if dot > 0 => {
            let (stem, extension) = name.split_at(file + dot);
            format!("{stem}.{code}{extension}")
        }
        _ => format!("{name}.{code}"),
    }
}

/// What a file was last found to hold, and what the machine said of it then.
struct Kept {
    size: u64,
    modified: SystemTime,
    code: String,
}

/// What each file was last found to hold, by where it is. The site reads its files once, as it
/// starts, so in life this is never asked twice; a spec run builds the site for each scenario
/// that needs one of its own, and in the TypeScript site this is converted from, reading every
/// file each time was about a third of what a build took. A file is read again when its size or
/// the time it was last changed is not what it was, which is what a deploy moves. One changed
/// to the same size without its time moving is missed, which a deploy does not do, since it
/// puts files down long after the ones they replace (`asset_names.feature`). Kept for the life
/// of the process, which is as long as the answer could be wanted, and no longer than the files
/// could be.
static KEPT: Mutex<BTreeMap<PathBuf, Kept>> = Mutex::new(BTreeMap::new());

fn code_of(path: &Path) -> io::Result<String> {
    let metadata = std::fs::metadata(path)?;
    let size = metadata.len();
    // As finely as the machine keeps it, so that two writes close together are told apart
    // wherever the machine can tell them apart.
    let modified = metadata.modified()?;

    // Nothing is left half done under the lock, so what another thread held when it panicked
    // is as good as it was. The lock is let go while the file is read: two threads reading the
    // same file find the same code, and the second to finish writes what the first did.
    if let Some(kept) = KEPT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(path)
        .filter(|kept| kept.size == size && kept.modified == modified)
    {
        return Ok(kept.code.clone());
    }

    let code: String = Sha256::digest(std::fs::read(path)?)
        .iter()
        .take(CODE_BYTES)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    KEPT.lock().unwrap_or_else(PoisonError::into_inner).insert(
        path.to_owned(),
        Kept {
            size,
            modified,
            code: code.clone(),
        },
    );
    Ok(code)
}
