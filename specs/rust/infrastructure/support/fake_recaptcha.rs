//! A fake of Google's reCAPTCHA siteverify, on a port of its own, which answers as a scenario says
//! and keeps what it was asked. It is a real server rather than something put in the place of the
//! client so that what the check puts on the wire, the method, the form and the secret key in it,
//! is what the scenarios look at.
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::fake_service::{Answer, asked, pairs_of, said, said_json};

/// What one request asked, read out of the form it was sent as.
#[derive(Debug, Clone)]
pub struct Asked {
    pub secret: String,
    pub token: String,
}

/// How the fake answers.
#[derive(Debug, Clone, Copy, Default)]
pub enum Answering {
    /// With its judgement of the token, as Google does.
    #[default]
    Judgement,
    /// With its judgement, after the check has stopped waiting.
    Late(Duration),
    /// With a failure.
    Failure,
    /// With a page rather than an answer.
    Page,
    /// With JSON that is not one of Google's answers, as a proxy does.
    SomethingElse,
}

#[derive(Debug)]
struct Told {
    scored: HashMap<String, f64>,
    disowned: HashSet<String>,
    /// What its answers say they were for. Registering, until a scenario says the answer came back
    /// for something else.
    answers_for: String,
    answering: Answering,
    asked: Vec<Asked>,
}

/// A fake of Google's reCAPTCHA siteverify, answering on a port of its own.
#[derive(Debug)]
pub struct FakeRecaptcha {
    port: u16,
    told: Arc<Mutex<Told>>,
    listening: JoinHandle<()>,
}

impl FakeRecaptcha {
    /// A fake of reCAPTCHA, listening on a port of its own until it is dropped.
    ///
    /// # Panics
    ///
    /// Where no port can be had on the machine's own address.
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let port = listener.local_addr().expect("its address").port();
        let told = Arc::new(Mutex::new(Told {
            scored: HashMap::new(),
            disowned: HashSet::new(),
            answers_for: "register".to_owned(),
            answering: Answering::default(),
            asked: Vec::new(),
        }));
        let answering = Arc::clone(&told);
        let listening = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let told = Arc::clone(&answering);
                tokio::spawn(async move {
                    let Some((_, _, body)) = asked(&mut stream).await else {
                        return;
                    };
                    // Sent as a form, which is how Google is asked.
                    let form = pairs_of(&body);
                    let sent = |name: &str| form.get(name).cloned().unwrap_or_default();
                    let token = sent("response");
                    let (how, answer) = {
                        let mut told = told.lock().expect("what it was told");
                        told.asked.push(Asked {
                            secret: sent("secret"),
                            token: token.clone(),
                        });
                        (told.answering, answer(&told, &token))
                    };
                    if let Answering::Late(by) = how {
                        tokio::time::sleep(by).await;
                    }
                    if let Answer::Said(answer) = answer {
                        let _ = stream.write_all(answer.as_bytes()).await;
                    }
                });
            }
        });
        Self {
            port,
            told,
            listening,
        }
    }

    /// What the fake has been told, held for as long as the answer is.
    ///
    /// # Panics
    ///
    /// Where a lock on what the fake was told has been poisoned by a panic while it was held.
    fn told(&self) -> std::sync::MutexGuard<'_, Told> {
        self.told.lock().expect("what it was told")
    }

    /// Where the check is told to send a token.
    pub fn verify_url(&self) -> String {
        format!("http://127.0.0.1:{}/recaptcha/api/siteverify", self.port)
    }

    /// Answers for `token` with `score`, as a token Google minted.
    ///
    /// # Panics
    ///
    /// Where a lock on what the fake was told has been poisoned by a panic while it was held.
    pub fn scores(&self, token: String, score: f64) {
        self.told().scored.insert(token, score);
    }

    /// Answers that `token` is one it will not stand behind.
    ///
    /// # Panics
    ///
    /// Where a lock on what the fake was told has been poisoned by a panic while it was held.
    pub fn will_not_accept(&self, token: String) {
        self.told().disowned.insert(token);
    }

    /// Answers that what it judged was `action` rather than registering.
    ///
    /// # Panics
    ///
    /// Where a lock on what the fake was told has been poisoned by a panic while it was held.
    pub fn says_the_answer_was_for(&self, action: &str) {
        action.clone_into(&mut self.told().answers_for);
    }

    /// Tells the fake how to answer from now on.
    ///
    /// # Panics
    ///
    /// Where a lock on what the fake was told has been poisoned by a panic while it was held.
    pub fn answers(&self, how: Answering) {
        self.told().answering = how;
    }

    /// What each request asked, in order.
    ///
    /// # Panics
    ///
    /// Where a lock on what the fake was told has been poisoned by a panic while it was held.
    pub fn asked(&self) -> Vec<Asked> {
        self.told().asked.clone()
    }
}

impl Drop for FakeRecaptcha {
    fn drop(&mut self) {
        self.listening.abort();
    }
}

fn answer(told: &Told, token: &str) -> Answer {
    match told.answering {
        Answering::Judgement | Answering::Late(_) => said_json("200 OK", &judgement(told, token)),
        // With a body that would read as a judgement if anything read it, which Google does not
        // send: it is how the scenario says the status is what the check goes by, rather than the
        // check being right because a failure happened to carry nothing to misread.
        Answering::Failure => said_json(
            "502 Bad Gateway",
            &json!({ "success": true, "score": 1, "action": told.answers_for }),
        ),
        Answering::Page => said(
            "200 OK",
            "Content-Type: text/html\r\n",
            "<!doctype html><html><body>Rate limited</body></html>",
        ),
        // JSON, and nothing of Google's in it: what something in the way answers with, and the one
        // kind of bad answer that reads as an answer far enough to be believed.
        Answering::SomethingElse => said_json("200 OK", &json!({ "error": "rate limited" })),
    }
}

/// Google's own shape. A token nobody scored is one it never minted, which is what an answer with
/// `success` false says; `error-codes` is sent with it because Google sends it, and is not
/// something the check reads.
///
/// A token a scenario has both scored and disowned gets the score back beside the refusal, which
/// Google never does. That is the point of it: it is how a scenario says the refusal is what the
/// check reads, rather than the check being right for want of a score to read.
fn judgement(told: &Told, token: &str) -> Value {
    let score = told.scored.get(token);
    let refused = told.disowned.contains(token) || score.is_none();
    let mut answer = if refused {
        json!({ "success": false, "error-codes": ["timeout-or-duplicate"] })
    } else {
        json!({
            "success": true,
            "challenge_ts": "2026-09-19T10:00:00Z",
            "hostname": "croquetscores.com",
        })
    };
    if let Some(score) = score {
        answer["score"] = json!(score);
        answer["action"] = json!(told.answers_for);
    }
    answer
}
