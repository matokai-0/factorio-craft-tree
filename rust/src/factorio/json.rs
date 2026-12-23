use serde_json::*;
use std::fs;

pub fn get_value_from_path(path: &str) -> std::result::Result<Value, String> {
    // 1. load file to string
    let string = match fs::read_to_string(path) {
        Ok(x) => x,
        Err(e) => return Err(e.to_string()),
    };

    // 2. convert string into json
    let value: Value = match serde_json::from_str(&string) {
        Ok(x) => x,
        Err(e) => return Err(e.to_string()),
    };

    return Ok(value);
}
