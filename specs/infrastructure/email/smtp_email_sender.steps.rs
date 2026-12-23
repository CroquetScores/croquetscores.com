//! The steps of `smtp_email_sender.feature`, carried out against a mail server of the scenario's
//! own: a small SMTP server written here, listening on a port of the machine's choosing, that
//! offers to encrypt or does not, takes the one user name and password, refuses the addresses it
//! is told to, and keeps every email it is handed. Not a harness of cargo's: cucumber reads the
//! feature and calls them, and there are no tests besides (AI.md section 1).
//!
//! The server is written here rather than taken from a crate because what the scenarios need of it
//! is small and particular, a server that will not encrypt and one that refuses an address among
//! it, and the crates that serve SMTP are mail servers for keeping mail, with far more besides.
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use croquetscores_application::ports::email::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::email::smtp_email_sender::{SmtpEmailSender, SmtpSettings};
use cucumber::{World, given, then, when};
use mail_parser::MessageParser;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

// A certificate made only for these scenarios, for "localhost", signed by a certificate authority
// made only for them, which the sender is told to trust. Nothing the site is deployed with. Not one
// certificate standing for both: rustls will not take a certificate authority's own certificate as
// a server's.
const CERTIFICATE_AUTHORITY: &str = include_str!("smtp_email_sender/ca.pem");
const CERTIFICATE: &str = include_str!("smtp_email_sender/cert.pem");
const PRIVATE_KEY: &str = include_str!("smtp_email_sender/key.pem");

const USER_NAME: &str = "site-user";
const PASSWORD: &str = "the-right-password";
const WRONG_PASSWORD: &str = "a-wrong-password";
const REFUSAL: &str = "550 No such mailbox here";

/// What the server was handed, and who signed in to it.
#[derive(Debug, Default)]
struct Received {
    emails: Vec<Vec<u8>>,
    signed_in_as: Vec<String>,
}

/// A mail server of the scenario's own.
#[derive(Debug)]
struct MailServer {
    port: u16,
    received: Arc<Mutex<Received>>,
    refused: Arc<Mutex<Vec<String>>>,
    listening: tokio::task::JoinHandle<()>,
}

impl Drop for MailServer {
    fn drop(&mut self) {
        self.listening.abort();
    }
}

impl MailServer {
    async fn start(encrypts: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("The machine gives a port to listen on.");
        let port = listener
            .local_addr()
            .expect("A listener has an address.")
            .port();
        let received = Arc::new(Mutex::new(Received::default()));
        let refused = Arc::new(Mutex::new(Vec::new()));
        let acceptor = encrypts.then(acceptor);
        let listening = {
            let received = Arc::clone(&received);
            let refused = Arc::clone(&refused);
            tokio::spawn(async move {
                while let Ok((stream, _)) = listener.accept().await {
                    let session = Session {
                        received: Arc::clone(&received),
                        refused: Arc::clone(&refused),
                    };
                    let acceptor = acceptor.clone();
                    tokio::spawn(async move { session.serve(stream, acceptor).await });
                }
            })
        };
        Self {
            port,
            received,
            refused,
            listening,
        }
    }

    fn received(&self) -> std::sync::MutexGuard<'_, Received> {
        self.received.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn acceptor() -> TlsAcceptor {
    let certificates = CertificateDer::pem_slice_iter(CERTIFICATE.as_bytes())
        .collect::<Result<Vec<_>, _>>()
        .expect("The scenarios' certificate is one.");
    let key =
        PrivateKeyDer::from_pem_slice(PRIVATE_KEY.as_bytes()).expect("The scenarios' key is one.");
    let config = tokio_rustls::rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certificates, key)
        .expect("The scenarios' certificate and key go together.");
    TlsAcceptor::from(Arc::new(config))
}

/// One connection to the server.
struct Session {
    received: Arc<Mutex<Received>>,
    refused: Arc<Mutex<Vec<String>>>,
}

/// How a conversation over one stream ended.
enum Ended {
    /// The client asked to encrypt, and was told to begin.
    Encrypt,
    /// The client said goodbye or went away.
    Over,
}

impl Session {
    async fn serve(self, mut stream: tokio::net::TcpStream, acceptor: Option<TlsAcceptor>) {
        if stream.write_all(b"220 localhost ESMTP\r\n").await.is_err() {
            return;
        }
        let offers_encryption = acceptor.is_some();
        let ended = self.converse(&mut stream, offers_encryption).await;
        if let (Ended::Encrypt, Some(acceptor)) = (ended, acceptor)
            && let Ok(mut encrypted) = acceptor.accept(stream).await
        {
            self.converse(&mut encrypted, false).await;
        }
    }

    // Answers one command after another, as a mail server does, until the client asks to encrypt
    // or goes. Where it encrypts, signing in is offered only once the connection is encrypted, as a
    // mail server that cares for its users' passwords does; nothing is taken from anyone who has
    // not signed in.
    async fn converse<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        stream: &mut S,
        offers_encryption: bool,
    ) -> Ended {
        let mut lines = BufReader::new(stream);
        let mut signed_in = false;
        loop {
            let Some(line) = read_line(&mut lines).await else {
                return Ended::Over;
            };
            let upper = line.to_ascii_uppercase();
            let answer = if upper.starts_with("EHLO") || upper.starts_with("HELO") {
                if offers_encryption {
                    "250-localhost\r\n250 STARTTLS".to_owned()
                } else {
                    "250-localhost\r\n250 AUTH PLAIN LOGIN".to_owned()
                }
            } else if upper == "STARTTLS" && offers_encryption {
                let _ = lines.get_mut().write_all(b"220 Ready to encrypt\r\n").await;
                return Ended::Encrypt;
            } else if upper.starts_with("AUTH ") {
                let password = self.sign_in(&mut lines, &line).await;
                signed_in = password.is_none();
                // A refusal that repeats the password it was given, as a careless server might,
                // so that a sender that passed on what the server said as it was would be seen to.
                password.map_or_else(
                    || "235 Signed in".to_owned(),
                    |password| format!("535 5.7.8 The password {password} is not known here"),
                )
            } else if upper.starts_with("MAIL FROM") {
                if signed_in {
                    "250 Ok".to_owned()
                } else {
                    "530 Sign in first".to_owned()
                }
            } else if upper.starts_with("RCPT TO") {
                let address = between_angles(&line);
                let refused = self
                    .refused
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .iter()
                    .any(|refused| refused.eq_ignore_ascii_case(address));
                if refused {
                    REFUSAL.to_owned()
                } else {
                    "250 Ok".to_owned()
                }
            } else if upper == "DATA" {
                if lines.get_mut().write_all(b"354 Go on\r\n").await.is_err() {
                    return Ended::Over;
                }
                let Some(email) = read_data(&mut lines).await else {
                    return Ended::Over;
                };
                self.received
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .emails
                    .push(email);
                "250 Kept".to_owned()
            } else if upper == "QUIT" {
                let _ = lines.get_mut().write_all(b"221 Goodbye\r\n").await;
                return Ended::Over;
            } else if upper == "RSET" || upper == "NOOP" {
                "250 Ok".to_owned()
            } else {
                "502 Not a command this server knows".to_owned()
            };
            if lines
                .get_mut()
                .write_all(format!("{answer}\r\n").as_bytes())
                .await
                .is_err()
            {
                return Ended::Over;
            }
        }
    }

    // Takes AUTH PLAIN, with what it says on the line or on the next, and AUTH LOGIN, and keeps
    // the user name of a sign in that was right. Gives nothing where it was right, and the password
    // it was given where it was not.
    async fn sign_in<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        lines: &mut BufReader<S>,
        line: &str,
    ) -> Option<String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let (user_name, password) = match words.get(1).map(|word| word.to_ascii_uppercase()) {
            Some(mechanism) if mechanism == "PLAIN" => {
                let given = if let Some(given) = words.get(2) {
                    (*given).to_owned()
                } else {
                    let _ = lines.get_mut().write_all(b"334 \r\n").await;
                    read_line(lines).await.unwrap_or_default()
                };
                let decoded = decoded(&given);
                let mut parts = decoded.split('\0').skip(1);
                (
                    parts.next().unwrap_or_default().to_owned(),
                    parts.next().unwrap_or_default().to_owned(),
                )
            }
            Some(mechanism) if mechanism == "LOGIN" => {
                let _ = lines.get_mut().write_all(b"334 VXNlcm5hbWU6\r\n").await;
                let user_name = decoded(&read_line(lines).await.unwrap_or_default());
                let _ = lines.get_mut().write_all(b"334 UGFzc3dvcmQ6\r\n").await;
                let password = decoded(&read_line(lines).await.unwrap_or_default());
                (user_name, password)
            }
            _ => return Some(String::new()),
        };
        if user_name != USER_NAME || password != PASSWORD {
            return Some(password);
        }
        self.received
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .signed_in_as
            .push(user_name);
        None
    }
}

fn decoded(base64: &str) -> String {
    STANDARD.decode(base64.trim()).map_or_else(
        |_| String::new(),
        |bytes| String::from_utf8_lossy(&bytes).into_owned(),
    )
}

fn between_angles(line: &str) -> &str {
    line.split_once('<')
        .and_then(|(_, rest)| rest.split_once('>'))
        .map_or("", |(address, _)| address)
}

// A line without its ending, or nothing where the client has gone.
async fn read_line<S: AsyncRead + Unpin>(lines: &mut BufReader<S>) -> Option<String> {
    let mut line = String::new();
    match lines.read_line(&mut line).await {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim_end_matches(['\r', '\n']).to_owned()),
    }
}

// What follows DATA, to the line that is only a full stop, with the full stop SMTP doubles at the
// start of a line taken off again.
async fn read_data<S: AsyncRead + Unpin>(lines: &mut BufReader<S>) -> Option<Vec<u8>> {
    let mut email = Vec::new();
    loop {
        let mut line = Vec::new();
        if lines.read_until(b'\n', &mut line).await.ok()? == 0 {
            return None;
        }
        if line == b".\r\n" || line == b".\n" {
            return Some(email);
        }
        let line = line.strip_prefix(b".").unwrap_or(&line);
        email.extend_from_slice(line);
    }
}

#[derive(Debug, Default, World)]
struct SmtpSending {
    server: Option<MailServer>,
    sender: Option<SmtpEmailSender>,
    password: Option<String>,
    moment: Option<ReadOnlyDate>,
    failure: Option<String>,
    sent: bool,
    held_port: Option<tokio::net::TcpSocket>,
}

impl SmtpSending {
    /// The scenario's mail server.
    ///
    /// # Panics
    ///
    /// Where there is none yet.
    fn server(&self) -> &MailServer {
        self.server.as_ref().expect("There is no mail server.")
    }

    fn sender_for(&mut self, port: u16, password: &str) {
        self.password = Some(password.to_owned());
        self.sender = Some(
            SmtpEmailSender::new(SmtpSettings {
                host: "localhost".to_owned(),
                port,
                user_name: USER_NAME.to_owned(),
                password: password.to_owned(),
                certificate_authority: Some(CERTIFICATE_AUTHORITY.to_owned()),
            })
            .expect("The scenarios' certificate is one the sender takes."),
        );
    }

    async fn send(&mut self, to: &str, from: &str, subject: &str, body: &str) {
        let sender = self
            .sender
            .as_ref()
            .expect("There is no SMTP email sender.");
        let at = self.moment.expect("The moment has not been set.");
        let sent = sender
            .send(
                OutgoingEmail {
                    to: to.to_owned(),
                    from: from.to_owned(),
                    reply_to: None,
                    subject: subject.to_owned(),
                    body: body.to_owned(),
                },
                at,
            )
            .await;
        self.sent = true;
        self.failure = sent.err().map(|failure| failure.to_string());
    }

    /// The one email the server was handed, read as a mail reader reads it.
    ///
    /// # Panics
    ///
    /// Where the server was handed none, or more than one.
    fn the_email(&self) -> mail_parser::Message<'static> {
        let received = self.server().received();
        let [email] = received.emails.as_slice() else {
            panic!(
                "The server was handed {} emails, and not one.",
                received.emails.len()
            );
        };
        MessageParser::default()
            .parse(email)
            .expect("The email the server was handed can be read.")
            .into_owned()
    }

    /// Why sending failed.
    ///
    /// # Panics
    ///
    /// Where it did not.
    fn failure(&self) -> &str {
        self.failure.as_deref().expect("SmtpSending did not fail.")
    }
}

const FROM: &str = "site@example.com";
const SUBJECT: &str = "A subject";
const BODY: &str = "<p>A body</p>";

#[given("a mail server that encrypts its connections")]
async fn a_server_that_encrypts(sending: &mut SmtpSending) {
    sending.server = Some(MailServer::start(true).await);
}

#[given("a mail server that does not encrypt its connections")]
async fn a_server_that_does_not_encrypt(sending: &mut SmtpSending) {
    sending.server = Some(MailServer::start(false).await);
}

#[given(expr = "a mail server that refuses the address {string}")]
fn a_server_that_refuses(sending: &mut SmtpSending, address: String) {
    sending
        .server()
        .refused
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(address);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(sending: &mut SmtpSending, moment: String) {
    // The feature writes a moment without the milliseconds.
    sending.moment = Some(
        ReadOnlyDate::from_str(&moment.replace('Z', ".000Z"))
            .expect("The scenario's moment is one a date can hold."),
    );
}

#[given("an SMTP email sender signing in with the right user name and password")]
fn a_sender_with_the_right_password(sending: &mut SmtpSending) {
    let port = sending.server().port;
    sending.sender_for(port, PASSWORD);
}

#[given("an SMTP email sender signing in with the wrong password")]
fn a_sender_with_the_wrong_password(sending: &mut SmtpSending) {
    let port = sending.server().port;
    sending.sender_for(port, WRONG_PASSWORD);
}

#[given("an SMTP email sender whose server cannot be reached")]
fn a_sender_whose_server_cannot_be_reached(sending: &mut SmtpSending) {
    // A port the scenario holds without listening on it, for as long as the scenario lasts, so that
    // a connection to it is refused and nothing else can take the port in the meantime.
    let socket = tokio::net::TcpSocket::new_v4().expect("The machine makes a socket.");
    socket
        .bind("127.0.0.1:0".parse().expect("An address."))
        .expect("The machine gives a port to hold.");
    let port = socket
        .local_addr()
        .expect("A bound socket has an address.")
        .port();
    sending.held_port = Some(socket);
    sending.sender_for(port, PASSWORD);
}

#[when(expr = "an email to {string} is sent through the server")]
async fn an_email_is_sent(sending: &mut SmtpSending, to: String) {
    sending.send(&to, FROM, SUBJECT, BODY).await;
}

#[when(expr = "an email to {string} is sent from {string} through the server")]
async fn an_email_is_sent_from(sending: &mut SmtpSending, to: String, from: String) {
    sending.send(&to, &from, SUBJECT, BODY).await;
}

#[when(expr = "an email to {string} is sent with the subject {string} through the server")]
async fn an_email_is_sent_with_the_subject(sending: &mut SmtpSending, to: String, subject: String) {
    sending.send(&to, FROM, &subject, BODY).await;
}

#[when(expr = "an email to {string} is sent with the body {string} through the server")]
async fn an_email_is_sent_with_the_body(sending: &mut SmtpSending, to: String, body: String) {
    sending.send(&to, FROM, SUBJECT, &body).await;
}

#[then(expr = "the server has received {int} email(s)")]
fn the_server_has_received(sending: &mut SmtpSending, count: usize) {
    assert_eq!(sending.server().received().emails.len(), count);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email is to {string}")]
fn the_email_is_to(sending: &mut SmtpSending, to: String) {
    let email = sending.the_email();
    let addresses: Vec<&str> = email
        .to()
        .into_iter()
        .flat_map(|to| to.mailboxes())
        .filter_map(|to| to.address())
        .collect();
    assert_eq!(addresses, [to.as_str()]);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email is from {string}")]
fn the_email_is_from(sending: &mut SmtpSending, from: String) {
    let email = sending.the_email();
    let addresses: Vec<&str> = email
        .from()
        .into_iter()
        .flat_map(|from| from.mailboxes())
        .filter_map(|from| from.address())
        .collect();
    assert_eq!(addresses, [from.as_str()]);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email's subject is {string}")]
fn the_subject_is(sending: &mut SmtpSending, subject: String) {
    assert_eq!(sending.the_email().subject(), Some(subject.as_str()));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email's HTML is {string}")]
fn the_html_is(sending: &mut SmtpSending, html: String) {
    let email = sending.the_email();
    let body = email.body_html(0).expect("The email has an HTML body.");
    assert_eq!(body.trim_end(), html);
}

#[then("the server was signed in to as the user name")]
fn signed_in_as_the_user_name(sending: &mut SmtpSending) {
    assert_eq!(sending.server().received().signed_in_as, [USER_NAME]);
}

#[then("sending fails")]
fn sending_fails(sending: &mut SmtpSending) {
    assert!(sending.sent, "Nothing was sent.");
    sending.failure();
}

#[then("the failure's message does not hold the password")]
fn the_failure_does_not_hold_the_password(sending: &mut SmtpSending) {
    let password = sending.password.as_deref().expect("There is no sender.");
    let failure = sending.failure();
    assert!(
        !failure.contains(password),
        "The failure holds the password: {failure}"
    );
}

#[then("the failure's message holds what the server said")]
fn the_failure_holds_what_the_server_said(sending: &mut SmtpSending) {
    let failure = sending.failure();
    let said = REFUSAL.trim_start_matches(|character: char| character.is_ascii_digit());
    assert!(
        failure.contains(said.trim()),
        "The failure does not say what the server said: {failure}"
    );
}

/// What the runner carries out of these steps: `smtp_email_sender.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/email/smtp_email_sender.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed.
                let writer = SmtpSending::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
