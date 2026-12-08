use std::collections::HashMap;

use base64::engine::general_purpose::URL_SAFE;
use base64::Engine;
use sha2::{Digest, Sha256};

pub struct Store {
    pub pair: HashMap<String, String>,
}

#[allow(dead_code)]
pub fn create_new(s: &Store, url: &str) -> String {
    let value = s.pair.get(url).map(String::as_str).unwrap_or("");
    let hash = Sha256::digest(value.as_bytes());
    URL_SAFE.encode(&hash[..12])
}
