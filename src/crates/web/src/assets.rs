//! The site's own files: the names they are served under (`asset_names.feature`), and the
//! serving of them (`assets.feature`). Each name carries a code made from the file's contents,
//! so that "keep this for a year and never ask again" is true rather than a hope: a file that
//! changes changes its name, and a name that has not changed cannot have changed its file.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt::Write as _;
use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use axum::Router;
use axum::extract::{ConnectInfo, Path as Named, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, RETRY_AFTER};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use croquetscores_application::failure::Failure;
use sha2::{Digest, Sha256};

use crate::errors::{Failed, not_there};
use crate::trusted_proxy::{Believed, counted_from, forwarded_for};

/// Where the site's own files are served from. Named here, where the addresses are made, rather
/// than spelled again wherever something has to know whether a request is for one.
pub const ASSETS_PATH: &str = "/assets/";

/// How many bytes of a file's SHA-256 its code is made of: eight characters once written, which
/// is short enough to read in an address and long enough that two versions of one file do not
/// share it.
const CODE_BYTES: usize = 4;

/// What a file is, by the end of its name, as a browser is told it. Anything else is served as
/// bytes of no kind in particular, which a browser told not to guess (`security_headers.rs`)
/// will not run or show as a page.
const CONTENT_TYPES: [(&str, &str); 18] = [
    (".css", "text/css; charset=utf-8"),
    (".js", "text/javascript; charset=utf-8"),
    // What Vite may build the admin's own files as besides its script and stylesheet
    // (admin_page.rs), which a browser told not to guess would refuse as bytes of no kind.
    (".mjs", "text/javascript; charset=utf-8"),
    (".map", "application/json; charset=utf-8"),
    (".wasm", "application/wasm"),
    (".woff", "font/woff"),
    (".ttf", "font/ttf"),
    (".json", "application/json; charset=utf-8"),
    (".svg", "image/svg+xml"),
    (".png", "image/png"),
    (".jpg", "image/jpeg"),
    (".jpeg", "image/jpeg"),
    (".webp", "image/webp"),
    (".avif", "image/avif"),
    (".gif", "image/gif"),
    (".ico", "image/x-icon"),
    (".woff2", "font/woff2"),
    (".txt", "text/plain; charset=utf-8"),
];

/// One of the site's files.
#[derive(Debug)]
pub struct Asset {
    /// Where the file is on disk.
    pub path: PathBuf,
    /// What it is sent as.
    pub content_type: &'static str,
    /// The name it is published under, carrying its code.
    pub public_name: String,
}

/// A file as a reader asked for it.
#[derive(Debug)]
pub struct Resolved<'assets> {
    /// The file the name was found to be, whether or not the name is its current one.
    pub asset: &'assets Asset,
    /// False where the reader asked by a name whose code is not the current one, or that carries
    /// none.
    pub current: bool,
}

/// The site's files, each by the name a page asks for it by.
#[derive(Debug)]
pub struct Assets {
    /// Each file by the name it has on disk.
    by_name: HashMap<String, Asset>,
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
        let Some(asset) = self.by_name.get(name) else {
            panic!("There is no asset named {name}.");
        };
        format!("{ASSETS_PATH}{}", asset.public_name)
    }

    /// The file a reader asked for by `requested`, the part of the address after
    /// [`ASSETS_PATH`], or none where there is no such file. A name may arrive carrying any
    /// code, one from a deploy ago among them, or none at all: the file it means is the same
    /// either way.
    #[must_use]
    pub fn resolve(&self, requested: &str) -> Option<Resolved<'_>> {
        without_code(requested)
            .into_iter()
            .chain([requested.to_owned()])
            .find_map(|name| self.by_name.get(&name))
            .map(|asset| Resolved {
                asset,
                current: requested == asset.public_name,
            })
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

    let mut by_name = HashMap::new();
    for (name, path) in files {
        let public_name = with_code(&name, &code_of(&path)?);
        let content_type = content_type_of(&name);
        by_name.insert(
            name,
            Asset {
                path,
                content_type,
                public_name,
            },
        );
    }
    Ok(Assets { by_name })
}

/// What the file `name` is, by the end of its name, as a browser is told it. The admin's files are
/// told it the same way (`admin_page.rs`).
pub(crate) fn content_type_of(name: &str) -> &'static str {
    CONTENT_TYPES
        .iter()
        .find(|(extension, _)| has_extension(name, extension))
        .map_or("application/octet-stream", |(_, content_type)| content_type)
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

/// Whether the file `name` ends in `extension`, which begins with a dot. A dot that begins a
/// file's name begins no extension, as for [`with_code`], so ".js" is not a script.
fn has_extension(name: &str, extension: &str) -> bool {
    let file = &name[name.rfind('/').map_or(0, |slash| slash + 1)..];
    file.len() > extension.len() && file.ends_with(extension)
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

/// The names a requested one may be with what [`with_code`] put in it taken out again, in the
/// order they are tried: "site.1a2b3c4d.css" may be "site.css", and "LICENCE.1a2b3c4d" may be
/// "LICENCE". A file whose own name looks like one of these is found by that name only where
/// none of these is a file.
fn without_code(name: &str) -> Vec<String> {
    let is_code = |written: &str| {
        written.len() == CODE_BYTES * 2
            && written
                .chars()
                .all(|character| matches!(character, '0'..='9' | 'a'..='f'))
    };
    let file = name.rfind('/').map_or(0, |slash| slash + 1);
    let mut names = Vec::new();
    if let Some((before, extension)) = name[file..].rsplit_once('.')
        && let Some((stem, code)) = before.rsplit_once('.')
        && !stem.is_empty()
        && is_code(code)
    {
        names.push(format!("{}{stem}.{extension}", &name[..file]));
    }
    if let Some((stem, code)) = name[file..].rsplit_once('.')
        && is_code(code)
    {
        names.push(format!("{}{stem}", &name[..file]));
    }
    names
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

    let code = Sha256::digest(std::fs::read(path)?)
        .iter()
        .take(CODE_BYTES)
        .fold(String::new(), |mut code, byte| {
            let _ = write!(code, "{byte:02x}");
            code
        });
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

/// What a file asked for by its current name is served with: it cannot come to mean a different
/// file, so it may be kept for as long as anyone likes, which is a year, in seconds.
const KEPT_FOR_A_YEAR: &str = "public, max-age=31536000, immutable";

/// What a file asked for by any other name is served with. An old code from a deploy ago, or
/// none at all, still serves the file, so that a page held in a browser's cache is not left
/// unstyled, but it is not promised to stay put.
const KEPT_FOR_A_MINUTE: &str = "public, max-age=60";

/// How many files one address may ask for in a minute. A cold page is drawn with a dozen at
/// most, and a browser keeps them for a year, so this is several hundred pages' worth: a club's
/// members share one address and a meeting's worth of them open the site together. It is there
/// to stop a program asking for files in thousands, and is meant to be out of sight of everyone
/// else; one that is reached by readers is too low.
pub const ASSET_REQUESTS_A_MINUTE: u32 = 3000;

/// How long an address's count is kept before it begins again.
const A_MINUTE: Duration = Duration::from_secs(60);

/// How many addresses are counted at once. The five thousand of the TypeScript site's rate
/// limiter by default is few enough that a run of requests from many addresses, which a range of
/// IPv6 addresses makes cheap, pushes an address out and so begins its count again; this many
/// takes twenty times the run. It is no defence against one who has the range, each address of
/// which is counted by itself, as it is in the TypeScript site. An address costs a few dozen
/// bytes.
const ADDRESSES_COUNTED: usize = 100_000;

/// The router given, with the files under [`ASSETS_PATH`] served from it, and each address's
/// requests for them counted. The count is on these routes alone, so that a page is never turned
/// away because of the files a reader has been asking for, and one asked for too often is told
/// to wait rather than read from disk again.
///
/// A name with no file is counted as a file is, since asking for names at random is how a
/// program would find which there are. The count is by the address `trusted_proxies` say a
/// request is to be read as coming from (`trusted_proxy.rs`), so that behind a load balancer it
/// is the reader's and not the balancer's.
///
/// The count is kept in this process. A second one would count for itself, and a reader could
/// have as many as there are, which is the cost of not keeping it in the database, where every
/// file read would be a write.
///
/// # Panics
///
/// Where one of `trusted_proxies` is neither an address nor a range, which the loader of the
/// site's settings refuses before anything is built. Or where the route it adds is at an address
/// already on the router, as `Router::merge` says, which is never so in practice, since no two of
/// the site's routes share one.
pub fn register_assets<S>(
    router: Router<S>,
    assets: Arc<Assets>,
    trusted_proxies: &[String],
    requests_a_minute: u32,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let limit = Arc::new(Limit {
        believed: Believed::of(trusted_proxies),
        most: requests_a_minute,
        counts: Mutex::new(Counts::default()),
    });
    let files =
        Router::new()
            .route(
                &format!("{ASSETS_PATH}{{*name}}"),
                get(move |Named(requested): Named<String>| async move {
                    serve(&assets, &requested).await
                }),
            )
            // A route layer, so that what is counted is what is under ASSETS_PATH and nothing
            // else: the router's fallback, which answers a page that is not there, is not one.
            .route_layer(from_fn_with_state(limit, limited));
    router.merge(files)
}

async fn serve(assets: &Assets, requested: &str) -> Response {
    // What a reader is shown for something that is not there is decided over the whole site by
    // the errors (`errors.feature`).
    let Some(Resolved { asset, current }) = assets.resolve(requested) else {
        return not_there();
    };
    // Read whole rather than streamed: the files are a page's stylesheet, scripts and pictures,
    // and none is so large that holding it while it is sent is worth the machinery of a stream.
    // A file that has gone since the site started is a fault of the deploy, not of the reader.
    let contents = match tokio::fs::read(&asset.path).await {
        Ok(contents) => contents,
        Err(failure) => return Failed(Box::new(failure)).into_response(),
    };
    (
        [
            (CONTENT_TYPE, asset.content_type),
            (
                CACHE_CONTROL,
                if current {
                    KEPT_FOR_A_YEAR
                } else {
                    KEPT_FOR_A_MINUTE
                },
            ),
        ],
        contents,
    )
        .into_response()
}

/// How often the files may be asked for, and how often each address has.
struct Limit {
    believed: Option<Believed>,
    most: u32,
    counts: Mutex<Counts>,
}

async fn limited(State(limit): State<Arc<Limit>>, request: Request, next: Next) -> Response {
    // The address of the connection is put on every request by the server that listens for the
    // site, where it is told to. A request without it is a server put together wrongly, and is
    // refused, so that it is noticed the first time a page is drawn: counted as though from one
    // address, every reader would share one reader's allowance, and nobody would know why.
    let Some(ConnectInfo(connection)) = request.extensions().get::<ConnectInfo<SocketAddr>>()
    else {
        return Failed(Failure::from(
            "The site's files were asked for over a connection with no address.",
        ))
        .into_response();
    };
    let connection = connection.ip();
    let forwarded = forwarded_for(request.headers());
    let address = counted_from(connection, &forwarded, limit.believed.as_ref());

    let wait = limit
        .counts
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .ask(address, Instant::now(), limit.most);
    match wait {
        None => next.run(request).await,
        Some(wait) => told_to_wait(wait),
    }
}

// The answer that says to wait is for the one who asked, now. The files are served to be kept
// for a year, so a cache that took this for the answer at that address would hand it to
// everyone after.
fn told_to_wait(wait: Duration) -> Response {
    // In whole seconds, rounded up, so that a reader who waits as long as they are told is let
    // through.
    let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    (
        StatusCode::TOO_MANY_REQUESTS,
        [
            (RETRY_AFTER, HeaderValue::from(seconds)),
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
    )
        .into_response()
}

/// Each address's count, which begins with the address's first request and is forgotten a minute
/// after, or after the window it was made with, as the TypeScript site's rate limiter counts.
/// Shared with the limit on questions to the help (`help_search.rs`), which counts by the machine's
/// clock as this does, and with the allowances of the public API (`api/v1/rate_limit.rs`), which
/// count a day as well as a minute and by a key as well as by an address.
pub(crate) struct Counts {
    window: Duration,
    by_address: HashMap<String, Count>,
    /// When each count still kept began, and whose it is, oldest first, so that the counts that
    /// are over are found at the front without looking at the rest.
    begun: VecDeque<(Instant, String)>,
}

impl Default for Counts {
    fn default() -> Self {
        Self::over(A_MINUTE)
    }
}

struct Count {
    began: Instant,
    asked: u32,
}

impl Counts {
    /// Counts that each begin again `window` after they began.
    pub(crate) fn over(window: Duration) -> Self {
        Self {
            window,
            by_address: HashMap::new(),
            begun: VecDeque::new(),
        }
    }

    /// Counts one request from `address`, and says how long it has to wait where it has asked
    /// more than `most` times this minute.
    pub(crate) fn ask(&mut self, address: String, now: Instant, most: u32) -> Option<Duration> {
        let (asked, left) = self.count(address, now);
        (asked > most).then_some(left)
    }

    /// Counts one request from `address`, and says how many it has made in its window, this one
    /// included, and how long is left of the window.
    pub(crate) fn count(&mut self, address: String, now: Instant) -> (u32, Duration) {
        let window = self.window;
        while self
            .begun
            .front()
            .is_some_and(|(began, _)| now.duration_since(*began) >= window)
        {
            self.forget_oldest();
        }
        let count = self
            .by_address
            .entry(address.clone())
            .or_insert_with(|| Count {
                began: now,
                asked: 0,
            });
        if count.asked == 0 {
            self.begun.push_back((now, address));
        }
        count.asked = count.asked.saturating_add(1);
        let counted = (
            count.asked,
            window.saturating_sub(now.duration_since(count.began)),
        );
        // The oldest count is the one pushed out, since it is the nearest to being over: never
        // the one just made, which is the newest.
        while self.by_address.len() > ADDRESSES_COUNTED {
            self.forget_oldest();
        }
        counted
    }

    fn forget_oldest(&mut self) {
        if let Some((_, address)) = self.begun.pop_front() {
            self.by_address.remove(&address);
        }
    }
}
