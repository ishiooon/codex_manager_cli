pub(crate) fn escape_json(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

pub(crate) fn redact_sensitive_text(text: &str) -> String {
    text.split_whitespace()
        .map(redact_token)
        .collect::<Vec<_>>()
        .join(" ")
}

fn redact_token(token: &str) -> String {
    let lowered = token.to_ascii_lowercase();

    if lowered.contains("token") || lowered.contains("password") || lowered.contains("secret") {
        return "[redacted]".to_string();
    }

    token.to_string()
}
