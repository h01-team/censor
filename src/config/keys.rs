use std::env;

pub fn admin_id() -> u64 {
    env::var("CENSOR_ADMIN_ID")
        .expect("CENSOR_ADMIN_ID not found in .env")
        .parse()
        .expect("CENSOR_ADMIN_ID is not a valid u64")
}

pub fn gemini_key() -> String {
    env::var("GEMINI_API_KEY").expect("GEMINI_API_KEY not found in .env")
}

pub fn message_key(user: u64) -> String {
    format!("dmsg:{}", user)
}
