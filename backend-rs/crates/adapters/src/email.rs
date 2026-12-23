//! Notifications by email over any SMTP relay, or in the log when none is configured.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use cyberdyne_domain::leads::Ask;
use cyberdyne_domain::notifications::{
    AskNotifier, LicenseDelivery, LicenseNotifier, UndeliveredLicense,
};
use lettre::message::header::{ContentType, To};
use lettre::message::{Mailbox, Mailboxes};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::settings::{EmailProvider, Settings};

const TIMEOUT: Duration = Duration::from_secs(10);

type SendError = Box<dyn std::error::Error + Send + Sync>;

pub struct Notifiers {
    pub asks: Arc<dyn AskNotifier>,
    pub licenses: Arc<dyn LicenseNotifier>,
}

/// SMTP needs a relay host, and a team inbox for asks. Whatever lacks its part is logged.
pub fn from_settings(settings: &Settings) -> Result<Notifiers, lettre::transport::smtp::Error> {
    let mailer = Mailer::from_settings(settings)?;
    let inbox = settings
        .email_admin_recipient
        .clone()
        .filter(|inbox| !inbox.is_empty());
    let asks: Arc<dyn AskNotifier> = match (mailer.clone(), inbox) {
        (Some(mailer), Some(inbox)) => Arc::new(TeamInbox { mailer, inbox }),
        _ => Arc::new(Log),
    };
    let licenses: Arc<dyn LicenseNotifier> = match mailer {
        Some(mailer) => Arc::new(mailer),
        None => Arc::new(Log),
    };
    Ok(Notifiers { asks, licenses })
}

/// Hides who an address belongs to but keeps its domain: `alice@example.com` becomes
/// `a***@example.com`. Text without an `@` keeps only its first letter.
pub fn redact_email(address: &str) -> String {
    let (local, domain) = match address.split_once('@') {
        Some((local, domain)) => (local, format!("@{domain}")),
        None => (address, String::new()),
    };
    let mut letters = local.chars();
    match (letters.next(), letters.next()) {
        (None, _) => domain,
        (Some(_), None) => format!("*{domain}"),
        (Some(first), Some(_)) => format!("{first}***{domain}"),
    }
}

struct Log;

fn ask_line(ask: &Ask) -> String {
    format!(
        "new ask received | id={} channel={} from={} product={}",
        ask.id,
        ask.channel,
        redact_email(&ask.email),
        ask.product_slug.as_deref().unwrap_or("-"),
    )
}

/// The key stays readable: without a relay, an operator delivers it from the log.
fn license_line(delivery: &LicenseDelivery) -> String {
    format!(
        "license issued | to={} product={:?} key={} expires={}",
        redact_email(&delivery.to_email),
        delivery.product_title,
        delivery.plaintext_key,
        delivery.expires_at.as_deref().unwrap_or("never"),
    )
}

#[async_trait]
impl AskNotifier for Log {
    async fn ask_received(&self, ask: &Ask) {
        tracing::info!("{}", ask_line(ask));
    }
}

#[async_trait]
impl LicenseNotifier for Log {
    async fn license_issued(&self, delivery: &LicenseDelivery) -> Result<(), UndeliveredLicense> {
        tracing::info!("{}", license_line(delivery));
        Ok(())
    }
}

#[derive(Clone)]
struct Mailer {
    relay: AsyncSmtpTransport<Tokio1Executor>,
    from: String,
}

impl Mailer {
    fn from_settings(settings: &Settings) -> Result<Option<Self>, lettre::transport::smtp::Error> {
        let host = settings.smtp_host.as_deref().filter(|h| !h.is_empty());
        let (EmailProvider::Smtp, Some(host)) = (settings.email_provider, host) else {
            return Ok(None);
        };
        let tls = if settings.smtp_use_tls {
            Tls::Required(TlsParameters::new(host.to_owned())?)
        } else {
            Tls::None
        };
        let mut relay = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host)
            .port(settings.smtp_port)
            .tls(tls)
            .timeout(Some(TIMEOUT));
        let username = settings.smtp_username.as_deref().unwrap_or_default();
        let password = settings.smtp_password.as_ref().map_or("", |p| p.expose());
        if !username.is_empty() && !password.is_empty() {
            relay = relay.credentials(Credentials::new(username.to_owned(), password.to_owned()));
        }
        Ok(Some(Self {
            relay: relay.build(),
            from: settings.email_from.clone(),
        }))
    }

    async fn send(&self, to: &str, subject: String, body: String) -> Result<(), SendError> {
        let message = Message::builder()
            .from(self.from.parse::<Mailbox>()?)
            .mailbox(To::from(to.parse::<Mailboxes>()?))
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body)?;
        self.relay.send(message).await?;
        Ok(())
    }
}

struct TeamInbox {
    mailer: Mailer,
    inbox: String,
}

#[async_trait]
impl AskNotifier for TeamInbox {
    async fn ask_received(&self, ask: &Ask) {
        let subject = format!("New {} ask from {}", ask.channel, ask.name);
        let or_dash = |text: &Option<String>| match text.as_deref() {
            None | Some("") => "-".to_owned(),
            Some(text) => text.to_owned(),
        };
        let body = format!(
            "A new ask was submitted.\n\n\
             Channel:  {}\n\
             Name:     {}\n\
             Email:    {}\n\
             Product:  {}\n\
             Source:   {}\n\
             Ask id:   {}\n\n\
             {}\n",
            ask.channel,
            ask.name,
            ask.email,
            or_dash(&ask.product_slug),
            or_dash(&ask.source_url),
            ask.id,
            ask.body,
        );
        if let Err(error) = self.mailer.send(&self.inbox, subject, body).await {
            tracing::warn!(id = %ask.id, error, "failed to email new-ask notification");
        }
    }
}

#[async_trait]
impl LicenseNotifier for Mailer {
    async fn license_issued(&self, delivery: &LicenseDelivery) -> Result<(), UndeliveredLicense> {
        let title = &delivery.product_title;
        let expiry = match &delivery.expires_at {
            Some(at) => format!("Expires: {at}\n"),
            None => String::new(),
        };
        let body = format!(
            "Thank you for your purchase of {title}.\n\n\
             License key: {}\n\
             {expiry}\n\
             Keep this key safe — it unlocks your access.\n",
            delivery.plaintext_key,
        );
        let subject = format!("Your {title} license key");
        let sent = self.send(&delivery.to_email, subject, body).await;
        sent.map_err(|error| {
            tracing::warn!(
                to = redact_email(&delivery.to_email),
                product = title,
                error,
                "failed to email license key"
            );
            UndeliveredLicense
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use cyberdyne_domain::leads::AskDraft;

    use super::*;

    #[test]
    fn addresses_are_redacted() {
        for (address, expected) in [
            ("alice@example.com", "a***@example.com"),
            ("bob.smith@cyberdyne.ai", "b***@cyberdyne.ai"),
            ("a@x.io", "*@x.io"),
            ("@x.io", "@x.io"),
            ("", ""),
            ("not-an-email", "n***"),
            ("x", "*"),
        ] {
            assert_eq!(redact_email(address), expected);
        }
    }

    #[test]
    fn logged_asks_hide_the_sender() {
        let draft = AskDraft {
            email: "alice@example.com".to_owned(),
            ..AskDraft::default()
        };
        let line = ask_line(&Ask::new(draft, Utc::now()));
        assert!(line.contains("from=a***@example.com"), "{line}");
        assert!(!line.contains("alice"), "{line}");
    }

    #[test]
    fn logged_licenses_hide_the_buyer_but_keep_the_key() {
        let line = license_line(&LicenseDelivery {
            to_email: "buyer@corp.com".to_owned(),
            product_title: "Blockchain Dev".to_owned(),
            plaintext_key: "ABCDE-FGHIJ".to_owned(),
            expires_at: Some("2027-01-01T00:00:00Z".to_owned()),
        });
        assert!(line.contains("to=b***@corp.com"), "{line}");
        assert!(!line.contains("buyer@corp.com"), "{line}");
        assert!(line.contains("key=ABCDE-FGHIJ"), "{line}");
    }
}
