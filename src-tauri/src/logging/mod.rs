pub fn sanitize_log(input: &str) -> String {
    let mut output = input.to_string();
    let sensitive_patterns = ["password", "slaptazodis", "secret", "token", "key"];
    for pattern in sensitive_patterns {
        if output.to_lowercase().contains(pattern) {
            output = "[REDACTED SENSITIVE INFO]".to_string();
            break;
        }
    }
    output
}

#[macro_export]
macro_rules! app_log {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        {
            let msg = format!($($arg)*);
            let sanitized = $crate::logging::sanitize_log(&msg);
            eprintln!("[IV Sistema] {}", sanitized);
        }
    };
}
