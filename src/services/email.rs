use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::configuration::EmailConfig;

pub trait EmailService {
    async fn send_email(&self, to: &str, subject: &str, content: &str) -> bool;

    async fn send_password_recovery_email(&self, to: &str, token: &str) -> bool {
        println!("[DEBUG] send_password_recovery_email: attempting to send email to {to} with token {token}");

        let subject = "Sparetime Travel: Password Recovery";
        let content = format!(
            r#"<div style="
                border: 1px solid black;
                padding: 20px;
                font-family: sans-serif;
                line-height: 2;
                font-size: 20px;
            ">
            <h1> Sparetime Travel: Password Recovery</h1>
            <p>Your password recovery token is: <strong>{token}</strong></p>
            <p>You have 30 minutes to reset your password with this token</strong></p>
            <p> You're welcome from Sparetime Travel</p>
            </div>"#
        );

        let result = self.send_email(to, subject, &content).await;
        println!("[DEBUG] send_password_recovery_email: email sending result: {result}");
        result
    }
}

pub struct EmailServiceLive {
    config: EmailConfig,
}

impl EmailServiceLive {
    pub fn new(config: EmailConfig) -> Self {
        Self { config }
    }
}

impl EmailService for EmailServiceLive {
    async fn send_email(&self, to: &str, subject: &str, content: &str) -> bool {
        println!("[DEBUG] send_email: attempting to send email to {to} with subject '{subject}'");
        println!(
            "[DEBUG] send_email: SMTP configuration - host: {}, port: {}",
            self.config.host, self.config.port
        );

        let to_address = match to.parse() {
            Ok(address) => address,
            Err(e) => {
                println!("[DEBUG] send_email: invalid recipient address: {e}");
                return false;
            }
        };

        let email = match Message::builder()
            .from("devlord@email.sparetime.travel".parse().unwrap())
            .to(to_address)
            .subject(subject)
            .header(ContentType::TEXT_HTML)
            .body(content.to_string())
        {
            Ok(message) => message,
            Err(e) => {
                println!("[DEBUG] send_email: failed to build message: {e}");
                return false;
            }
        };

        let creds = Credentials::new(self.config.username.clone(), self.config.password.clone());

        let mailer = match AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&self.config.host) {
            Ok(builder) => builder.port(self.config.port).credentials(creds).build(),
            Err(e) => {
                println!("[DEBUG] send_email: failed to configure SMTP transport: {e}");
                return false;
            }
        };

        println!("[DEBUG] send_email: created mail session");
        println!("[DEBUG] send_email: sending now");

        match mailer.send(email).await {
            Ok(_) => {
                println!("[DEBUG] send_email: email sent successfully to {to}");
                true
            }
            Err(e) => {
                println!("[DEBUG] send_email: failed to send email: {e}");
                false
            }
        }
    }
}
