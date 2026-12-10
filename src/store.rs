use std::collections::HashMap;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};

pub struct Store {
    pub by_code: HashMap<String, String>, // code, url for redirects
    pub by_url: HashMap<String, String>,  // url, actual link
}

pub fn create_new(s: &mut Store, url: &str) -> String {
    if let Some(existing_code) = s.by_url.get(url) {
        return existing_code.clone();
    }

    let hash = Sha256::digest(url.as_bytes());
    let code = URL_SAFE_NO_PAD.encode(&hash[..12]);

    s.by_url.insert(url.to_string(), code.clone());
    s.by_code.insert(code.clone(), url.to_string());

    code
}
