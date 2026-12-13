//! Sending an email by handing it to a mail server over SMTP (`smtp_email_sender.feature`), which
//! is how the old site and the TypeScript site send their email, through Brevo's relay. It is what
//! stands in for the file email sender wherever the email is to leave the machine.

use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use croquetscores_application::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Certificate, Tls, TlsParameters};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

/// Where the mail server is and who the site signs in to it as. Written out for debugging without
/// the password.
#[derive(Clone, PartialEq, Eq)]
pub struct SmtpSettings {
    /// The mail server's name.
    pub host: String,
    /// The port it is reached on.
    pub port: u16,
    /// Who the site signs in as.
    pub user_name: String,
    /// The password it signs in with.
    pub password: String,
    /// A certificate to trust as well as the computer's own, in PEM. Only a server with a
    /// certificate of its own making needs one, which is the scenarios' and nothing the site is
    /// deployed with.
    pub certificate_authority: Option<String>,
}

impl std::fmt::Debug for SmtpSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SmtpSettings")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("user_name", &self.user_name)
            .field(
                "certificate_authority",
                &self.certificate_authority.is_some(),
            )
            .finish_non_exhaustive()
    }
}

// The moment as the time an email's date is written from.
fn dated(at: ReadOnlyDate) -> Result<SystemTime, Failure> {
    let since = Duration::from_millis(
        u64::try_from(at.to_millis()).map_err(|_| "An email cannot be dated before 1970.")?,
    );
    Ok(SystemTime::UNIX_EPOCH + since)
}

// The standard port for a connection that is encrypted from its first byte. Every other port
// begins in the clear and is then asked to encrypt, which is what 587, the port Brevo's relay is
// used on, does.
const IMPLICIT_TLS_PORT: u16 = 465;

/// The sender, handing each email to the mail server its settings name.
#[derive(Debug)]
pub struct SmtpEmailSender {
    settings: SmtpSettings,
    transport: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpEmailSender {
    /// A sender for the mail server `settings` names. Nothing is sent, and the server is not
    /// reached, until an email is.
    ///
    /// # Errors
    ///
    /// Where the certificate to trust is not one.
    pub fn new(settings: SmtpSettings) -> Result<Self, Failure> {
        let mut tls = TlsParameters::builder(settings.host.clone());
        if let Some(pem) = &settings.certificate_authority {
            tls = tls.add_root_certificate(Certificate::from_pem(pem.as_bytes())?);
        }
        let tls = tls.build_rustls()?;
        // Required rather than tried: a server that offers no encryption would otherwise be signed
        // in to in the clear, and the password and every link that signs a reader in would go over
        // the network readable.
        let tls = if settings.port == IMPLICIT_TLS_PORT {
            Tls::Wrapper(tls)
        } else {
            Tls::Required(tls)
        };
        let transport = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&settings.host)
            .port(settings.port)
            .tls(tls)
            .credentials(Credentials::new(
                settings.user_name.clone(),
                settings.password.clone(),
            ))
            .build();
        Ok(Self {
            settings,
            transport,
        })
    }

    // Not replaced where the password is empty, which would put the mask between every character
    // of what the server said. A server may repeat what it was sent as it was sent, so the forms of
    // the password that go over the wire, in base64 alone and as the whole of AUTH PLAIN, are taken
    // out as well as the password itself.
    fn without_password(&self, said: &str) -> String {
        let SmtpSettings {
            user_name,
            password,
            ..
        } = &self.settings;
        if password.is_empty() {
            return said.to_owned();
        }
        [
            STANDARD.encode(format!("\0{user_name}\0{password}")),
            STANDARD.encode(password),
            password.clone(),
        ]
        .iter()
        .fold(said.to_owned(), |said, secret| {
            said.replace(secret.as_str(), "***")
        })
    }

    // Thrown with the server's own words, so whoever reads the log can see why; the password is
    // taken out in case a server repeats what it was given.
    fn failed(&self, said: &dyn std::fmt::Display) -> Failure {
        format!(
            "Sending the email failed: {}",
            self.without_password(&said.to_string())
        )
        .into()
    }
}

#[async_trait]
impl EmailSender for SmtpEmailSender {
    // Dated at the moment it is sent as, and not by the machine's clock, which is what the email
    // would otherwise be dated by: so that an email is dated as the queue says it was sent, and the
    // date can be set by whatever sets the queue's moment.
    async fn send(&self, email: OutgoingEmail, at: ReadOnlyDate) -> Result<(), Failure> {
        let mailbox = |address: &str| -> Result<Mailbox, Failure> {
            address.parse().map_err(|failure| self.failed(&failure))
        };
        let mut message = Message::builder()
            .from(mailbox(&email.from)?)
            .to(mailbox(&email.to)?)
            .subject(email.subject)
            .date(dated(at)?)
            // The body is HTML already, written by the email writer, and is sent as HTML.
            .header(ContentType::TEXT_HTML);
        if let Some(reply_to) = &email.reply_to {
            message = message.reply_to(mailbox(reply_to)?);
        }
        let message = message
            .body(email.body)
            .map_err(|failure| self.failed(&failure))?;
        self.transport
            .send(message)
            .await
            .map_err(|failure| self.failed(&failure))?;
        Ok(())
    }
}
