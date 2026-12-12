//! A fake of Have I Been Pwned's range search, on a port of its own, which answers as the service
//! does: the rest of every breached hash beginning with the five characters asked about. It knows
//! only what a scenario tells it, answers however the scenario says, and keeps everything it was
//! sent. Stopping it leaves nothing listening, which is as unreachable as a service gets.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

/// The rest of a hash nobody's password has, which every list carries, as every real answer
/// carries several hundred: an answer with nothing in it is not the list, and the check says so.
const FILLER: &str = "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF:1";

/// How the fake answers.
#[derive(Debug, Clone, Copy, Default)]
pub enum Answering {
    /// With the list, as the service does.
    #[default]
    List,
    /// With the list, after the check has stopped waiting.
    Late(Duration),
    /// With a failure.
    Failure,
    /// With a page rather than a list, as a proxy would.
    Page,
    /// With nothing at all.
    Nothing,
    /// With far more than any list holds, every line of it shaped as the list's are, so that only
    /// how much of it there is tells it from one.
    TooMuch,
}

/// What the fake has been told, and everything it has been sent.
#[derive(Debug, Default)]
struct Told {
    known: Vec<String>,
    answering: Answering,
    sent: Vec<String>,
}

/// The fake, listening until it is stopped or dropped.
#[derive(Debug)]
pub struct FakeHaveIBeenPwned {
    port: u16,
    told: Arc<Mutex<Told>>,
    listening: JoinHandle<()>,
}

/// An answer over HTTP with the status `status`, carrying `body` as plain text.
fn answer(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

impl FakeHaveIBeenPwned {
    /// Starts the fake, listening on a port of its own, knowing no breached password and answering
    /// with a list.
    ///
    /// # Panics
    ///
    /// Where no port on the loopback address can be had, or its address cannot be read.
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let port = listener.local_addr().expect("its address").port();
        let told: Arc<Mutex<Told>> = Arc::default();
        let answering = Arc::clone(&told);
        let listening = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let told = Arc::clone(&answering);
                tokio::spawn(async move {
                    let mut asked = Vec::new();
                    let mut buffer = [0_u8; 1024];
                    while !asked.ends_with(b"\r\n\r\n") {
                        match stream.read(&mut buffer).await {
                            Ok(0) | Err(_) => return,
                            Ok(read) => asked.extend_from_slice(&buffer[..read]),
                        }
                    }
                    let asked = String::from_utf8_lossy(&asked).into_owned();
                    let path = asked
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or_default()
                        .to_owned();
                    let prefix = path.rsplit('/').next().unwrap_or_default().to_owned();
                    let (how, list) = {
                        let mut told = told.lock().expect("what it was told");
                        told.sent.push(asked);
                        let mut lines: Vec<String> = told
                            .known
                            .iter()
                            .filter_map(|hash| hash.strip_prefix(&prefix))
                            .map(|rest| format!("{rest}:3"))
                            .collect();
                        lines.push(FILLER.to_owned());
                        (told.answering, lines.join("\r\n"))
                    };
                    let answered = match how {
                        Answering::List => answer("200 OK", &list),
                        Answering::Late(by) => {
                            tokio::time::sleep(by).await;
                            answer("200 OK", &list)
                        }
                        Answering::Failure => answer("503 Service Unavailable", ""),
                        Answering::Page => {
                            answer("200 OK", "<html><body>Sign in to the network</body></html>")
                        }
                        Answering::Nothing => answer("200 OK", ""),
                        Answering::TooMuch => {
                            let lines: Vec<String> = (0..100_000_u64)
                                .map(|line| format!("{line:035X}:1"))
                                .collect();
                            answer("200 OK", &lines.join("\r\n"))
                        }
                    };
                    let _ = stream.write_all(answered.as_bytes()).await;
                });
            }
        });
        Self {
            port,
            told,
            listening,
        }
    }

    /// Where the fake answers a range search, with the five characters after it.
    pub fn range(&self) -> String {
        format!("http://127.0.0.1:{}/range/", self.port)
    }

    /// Tells the fake that the password whose SHA-1 is `hash` has been breached.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    pub fn knows(&self, hash: String) {
        self.told.lock().expect("what it was told").known.push(hash);
    }

    /// Tells the fake how to answer from now on.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    pub fn answers(&self, how: Answering) {
        self.told.lock().expect("what it was told").answering = how;
    }

    /// Everything the fake has been sent, each request as it arrived.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was told has been poisoned by a panic while it was held.
    pub fn sent(&self) -> Vec<String> {
        self.told.lock().expect("what it was told").sent.clone()
    }

    /// Stops listening, so that asking it finds nothing there.
    pub fn stop(&self) {
        self.listening.abort();
    }
}

impl Drop for FakeHaveIBeenPwned {
    fn drop(&mut self) {
        self.listening.abort();
    }
}
