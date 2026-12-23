//! Notifications against a local stand-in for an SMTP relay.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::{Arc, Mutex};

use chrono::Utc;
use cyberdyne_adapters::email;
use cyberdyne_adapters::settings::Settings;
use cyberdyne_domain::leads::{Ask, AskChannel, AskDraft};
use cyberdyne_domain::notifications::LicenseDelivery;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// Accepts every message, and keeps everything clients said.
struct Relay {
    port: u16,
    heard: Arc<Mutex<String>>,
}

impl Relay {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let heard = Arc::<Mutex<String>>::default();
        let log = heard.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                Self::converse(stream, &log).await;
            }
        });
        Self { port, heard }
    }

    async fn converse(stream: TcpStream, log: &Mutex<String>) {
        let mut stream = BufReader::new(stream);
        let mut in_message = false;
        stream.write_all(b"220 relay\r\n").await.unwrap();
        loop {
            let mut line = String::new();
            if stream.read_line(&mut line).await.unwrap_or(0) == 0 {
                return;
            }
            log.lock().unwrap().push_str(&line);
            let answer = match line.get(..4).unwrap_or(&line) {
                _ if in_message && line != ".\r\n" => continue,
                "EHLO" => "250-relay\r\n250 AUTH PLAIN\r\n",
                "DATA" => "354 go on\r\n",
                "AUTH" => "235 welcome\r\n",
                _ => "250 ok\r\n",
            };
            in_message = answer.starts_with("354");
            stream.write_all(answer.as_bytes()).await.unwrap();
        }
    }

    fn settings(&self, more: &[(&str, &str)]) -> Settings {
        let port = self.port.to_string();
        let mut vars = vec![
            ("EMAIL_PROVIDER", "smtp"),
            ("SMTP_HOST", "127.0.0.1"),
            ("SMTP_PORT", port.as_str()),
            ("SMTP_USE_TLS", "false"),
        ];
        vars.extend(more);
        settings(&vars)
    }

    fn heard(&self) -> String {
        std::mem::take(&mut self.heard.lock().unwrap())
    }
}

fn settings(vars: &[(&str, &str)]) -> Settings {
    let owned = vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned()));
    Settings::from_vars(owned).unwrap()
}

fn ask() -> Ask {
    let draft = AskDraft {
        channel: AskChannel::ContactForm,
        name: "Ada Lovelace".to_owned(),
        email: "lead@example.com".to_owned(),
        body: "I'd like to talk about a project.".to_owned(),
        product_slug: Some("consulting".to_owned()),
        source_url: None,
    };
    Ask::new(draft, Utc::now())
}

fn license(expires_at: Option<&str>) -> LicenseDelivery {
    LicenseDelivery {
        to_email: "buyer@example.com".to_owned(),
        product_title: "MATLAB Mastery".to_owned(),
        plaintext_key: "CYBR-1234-ABCD".to_owned(),
        expires_at: expires_at.map(str::to_owned),
    }
}

fn assert_contains(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "no {part:?} in:\n{text}");
    }
}

#[tokio::test]
async fn the_team_inbox_gets_the_whole_ask() {
    let relay = Relay::start().await;
    let settings = relay.settings(&[("EMAIL_ADMIN_RECIPIENT", "ops@cyberdynecorp.ai, b@x.io")]);
    let ask = ask();
    let notifiers = email::from_settings(&settings).unwrap();
    notifiers.asks.ask_received(&ask).await;
    let heard = relay.heard();
    let id = format!("Ask id:   {}", ask.id);
    assert_contains(
        &heard,
        &[
            "MAIL FROM:<no-reply@cyberdynecorp.ai>",
            "RCPT TO:<ops@cyberdynecorp.ai>",
            "RCPT TO:<b@x.io>",
            "From: no-reply@cyberdynecorp.ai\r\n",
            "To: ops@cyberdynecorp.ai, b@x.io\r\n",
            "Subject: New contact_form ask from Ada Lovelace\r\n",
            "Content-Type: text/plain; charset=utf-8\r\n",
            "Channel:  contact_form\r\n",
            "Name:     Ada Lovelace\r\n",
            "Email:    lead@example.com\r\n",
            "Product:  consulting\r\n",
            "Source:   -\r\n",
            &id,
            "I'd like to talk about a project.\r\n",
        ],
    );
    assert!(!heard.contains("AUTH"), "no credentials were configured");
}

#[tokio::test]
async fn a_name_cannot_add_headers() {
    let relay = Relay::start().await;
    let settings = relay.settings(&[("EMAIL_ADMIN_RECIPIENT", "ops@x.io")]);
    let ask = Ask {
        name: "Ada\r\nBcc: victim@x.io".to_owned(),
        ..ask()
    };
    let notifiers = email::from_settings(&settings).unwrap();
    notifiers.asks.ask_received(&ask).await;
    let heard = relay.heard();
    let (_, message) = heard.split_once("DATA\r\n").unwrap();
    let (headers, _) = message.split_once("\r\n\r\n").unwrap();
    assert_contains(headers, &["Subject: "]);
    assert!(!headers.contains("Bcc"), "{headers}");
}

#[tokio::test]
async fn buyers_get_their_key_and_its_expiry_if_any() {
    let relay = Relay::start().await;
    let credentials = [("SMTP_USERNAME", "user"), ("SMTP_PASSWORD", "secret")];
    let notifiers = email::from_settings(&relay.settings(&credentials)).unwrap();
    let expiring = license(Some("2027-01-01T00:00:00Z"));
    notifiers.licenses.license_issued(&expiring).await.unwrap();
    assert_contains(
        &relay.heard(),
        &[
            // user and secret, each after a NUL, in base64.
            "AUTH PLAIN AHVzZXIAc2VjcmV0",
            "RCPT TO:<buyer@example.com>",
            "Subject: Your MATLAB Mastery license key\r\n",
            "License key: CYBR-1234-ABCD\r\n",
            "Expires: 2027-01-01T00:00:00Z\r\n",
        ],
    );
    notifiers
        .licenses
        .license_issued(&license(None))
        .await
        .unwrap();
    let perpetual = relay.heard();
    assert_contains(&perpetual, &["CYBR-1234-ABCD"]);
    assert!(!perpetual.contains("Expires:"), "{perpetual}");
}

#[tokio::test]
async fn only_a_lost_license_is_raised() {
    let unreachable = [
        ("EMAIL_PROVIDER", "smtp"),
        ("SMTP_HOST", "127.0.0.1"),
        ("SMTP_PORT", "1"),
        ("EMAIL_ADMIN_RECIPIENT", "ops@x.io"),
    ];
    let notifiers = email::from_settings(&settings(&unreachable)).unwrap();
    notifiers.asks.ask_received(&ask()).await;
    // The message is the only copy of the key.
    let lost = notifiers.licenses.license_issued(&license(None)).await;
    assert!(lost.is_err());
}

#[tokio::test]
async fn nothing_is_sent_in_the_clear_when_tls_is_on() {
    let relay = Relay::start().await;
    let settings = relay.settings(&[
        ("SMTP_USE_TLS", "true"),
        ("SMTP_USERNAME", "user"),
        ("SMTP_PASSWORD", "secret"),
    ]);
    let notifiers = email::from_settings(&settings).unwrap();
    let sent = notifiers.licenses.license_issued(&license(None)).await;
    assert!(sent.is_err());
    let heard = relay.heard();
    assert!(heard.starts_with("EHLO"), "{heard}");
    assert!(
        !heard.contains("AUTH") && !heard.contains("MAIL"),
        "{heard}"
    );
}

#[tokio::test]
async fn asks_need_a_team_inbox_but_licenses_do_not() {
    let relay = Relay::start().await;
    for inbox in [&[][..], &[("EMAIL_ADMIN_RECIPIENT", "")]] {
        let notifiers = email::from_settings(&relay.settings(inbox)).unwrap();
        notifiers.asks.ask_received(&ask()).await;
        assert_eq!(relay.heard(), "");
        notifiers
            .licenses
            .license_issued(&license(None))
            .await
            .unwrap();
        assert_contains(&relay.heard(), &["CYBR-1234-ABCD"]);
    }
}

#[tokio::test]
async fn without_smtp_or_a_host_nothing_is_sent() {
    let relay = Relay::start().await;
    for change in [("EMAIL_PROVIDER", "logging"), ("SMTP_HOST", "")] {
        let settings = relay.settings(&[("EMAIL_ADMIN_RECIPIENT", "ops@x.io"), change]);
        let notifiers = email::from_settings(&settings).unwrap();
        notifiers.asks.ask_received(&ask()).await;
        notifiers
            .licenses
            .license_issued(&license(None))
            .await
            .unwrap();
        assert_eq!(relay.heard(), "");
    }
}
