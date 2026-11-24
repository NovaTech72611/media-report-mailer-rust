use std::env;

pub const SEND_PATH: &str = "/v1/email/send";
pub const CANONICAL_IMPORT: &str = "infrai.email.send";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamingUser {
    pub email: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportJob {
    pub user: StreamingUser,
    pub pdf_body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailRequest {
    pub to: String,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryError {
    MissingApiKey,
    MissingRecipient,
    ReportNotGenerated,
    ApiRejected(String),
}

pub fn build_email(job: &ReportJob) -> Result<EmailRequest, DeliveryError> {
    if job.user.email.trim().is_empty() {
        return Err(DeliveryError::MissingRecipient);
    }
    if job.pdf_body.trim().is_empty() {
        return Err(DeliveryError::ReportNotGenerated);
    }
    Ok(EmailRequest {
        to: job.user.email.clone(),
        subject: format!("Your streaming report, {}", job.user.display_name),
        body: job.pdf_body.clone(),
    })
}

pub async fn deliver_report(job: ReportJob) -> Result<EmailRequest, DeliveryError> {
    let key = env::var("INFRAI_API_KEY").map_err(|_| DeliveryError::MissingApiKey)?;
    let request = build_email(&job)?;
    let response = ureq::post(&format!("https://api.infrai.cc{}", SEND_PATH))
        .set("Authorization", &format!("Bearer {key}"))
        .set("Content-Type", "application/json")
        .send_string(&json_body(&request));
    let envelope = match response {
        Ok(response) => response.into_string().unwrap_or_default(),
        Err(error) => return Err(DeliveryError::ApiRejected(error.to_string())),
    };
    if !envelope.contains("\"ok\":true") {
        return Err(DeliveryError::ApiRejected(envelope));
    }
    Ok(request)
}

pub fn api_request(request: &EmailRequest) -> String {
    format!(
        "POST {}\\nAuthorization: Bearer $INFRAI_API_KEY\\nContent-Type: application/json\\n\\n{}",
        SEND_PATH,
        json_body(request)
    )
}

fn json_body(request: &EmailRequest) -> String {
    format!(
        "{{\"to\":\"{}\",\"subject\":\"{}\",\"body\":\"{}\"}}",
        json_escape(&request.to),
        json_escape(&request.subject),
        json_escape(&request.body)
    )
}

fn json_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if character.is_control() => {
                escaped.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => escaped.push(character),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_generated_report_with_a_recipient_becomes_an_email() {
        let job = ReportJob {
            user: StreamingUser {
                email: "viewer@example.com".into(),
                display_name: "Mina".into(),
            },
            pdf_body: "PDF report: 12 hours streamed".into(),
        };
        let request = build_email(&job).expect("complete report should be delivered");
        assert_eq!(request.to, "viewer@example.com");
        assert_eq!(request.subject, "Your streaming report, Mina");
        assert!(matches!(
            build_email(&ReportJob {
                pdf_body: String::new(),
                ..job
            }),
            Err(DeliveryError::ReportNotGenerated)
        ));
    }

    #[test]
    fn request_json_escapes_values() {
        let request = EmailRequest {
            to: "a@example.com".into(),
            subject: "say \"hi\"".into(),
            body: "line 1\nline 2".into(),
        };
        assert!(api_request(&request).contains(r#""subject":"say \"hi\""#));
        assert!(api_request(&request).contains(r#""body":"line 1\nline 2"#));
    }
}
