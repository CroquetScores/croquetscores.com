//! What the program is asked: which languages, where to write, and which pictures. All of it is
//! checked here, before anything is made, so that a mistyped option or a folder that is not a
//! language is said at once and not after a database, a site and a browser have been made for it.
use std::path::{Path, PathBuf};

/// A language the pictures are taken in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Language {
    /// Its folder of `docs/help`, such as `welsh`.
    pub folder: String,
    /// What the site calls it, such as `cy`.
    pub tag: &'static str,
}

/// What the program was asked.
#[derive(Clone, Debug)]
pub struct Asked {
    /// The languages, in the order named.
    pub languages: Vec<Language>,
    /// The directory each language's folder is written beneath.
    pub out: PathBuf,
    /// The names of the only pictures to take, where some were named.
    pub only: Option<Vec<String>>,
}

// Each language folder of docs/help and what the site calls its language. Written out here, since
// the folders are named for the language in English and the site knows a language by its tag, and
// nothing the site serves joins the two. A folder added to docs/help without a line here is
// refused as not a language, which says where the line is missing.
const LANGUAGES: [(&str, &str); 12] = [
    ("afrikaans", "af"),
    ("czech", "cs"),
    ("egyptian", "ar-EG"),
    ("english", "en"),
    ("german", "de"),
    ("greek", "el"),
    ("latvian", "lv"),
    ("norwegian", "nb"),
    ("portuguese", "pt"),
    ("spanish", "es"),
    ("swedish", "sv"),
    ("welsh", "cy"),
];

/// What `arguments` ask, the language folders being those of `help`, which is also where the
/// pictures are written unless `--out` says otherwise.
///
/// # Errors
///
/// Where an option is not one, an option has nothing after it, no language folder is named, or
/// one named is not a language folder of `help`, saying which.
pub fn asked(arguments: &[String], help: &Path) -> Result<Asked, String> {
    let mut folders = Vec::new();
    let mut out = None;
    let mut only = None;
    let mut given = arguments.iter();
    while let Some(argument) = given.next() {
        match argument.as_str() {
            "--out" => {
                let directory = given
                    .next()
                    .filter(|directory| !directory.starts_with("--"))
                    .ok_or("--out needs a directory after it.")?;
                out = Some(PathBuf::from(directory));
            }
            "--only" => {
                let names = given
                    .next()
                    .filter(|names| !names.starts_with("--"))
                    .ok_or(
                        "--only needs the names of pictures after it, such as: new-tournament",
                    )?;
                only = Some(names.split(',').map(str::to_owned).collect());
            }
            option if option.starts_with('-') => {
                return Err(format!(
                    "{option} is not an option. The options are --out and --only."
                ));
            }
            folder => folders.push(folder.to_owned()),
        }
    }
    if folders.is_empty() {
        return Err("Say which language folders, such as: welsh french".to_owned());
    }
    let languages = folders
        .into_iter()
        .map(|folder| language_folder(folder, help))
        .collect::<Result<_, _>>()?;
    Ok(Asked {
        languages,
        out: out.unwrap_or_else(|| help.to_path_buf()),
        only,
    })
}

// A folder is a language's name and nothing that could climb out of docs/help, and is there.
fn language_folder(folder: String, help: &Path) -> Result<Language, String> {
    let named = folder.bytes().all(|letter| letter.is_ascii_lowercase()) && !folder.is_empty();
    match LANGUAGES.iter().find(|(known, _)| *known == folder) {
        Some((_, tag)) if named && help.join(&folder).is_dir() => Ok(Language { folder, tag }),
        _ => Err(format!(
            "\"{folder}\" is not a language folder of docs/help."
        )),
    }
}
