pub mod cors;
pub mod rate;
pub mod validate;

use serde_json::json;

pub fn json_error(msg: &str) -> serde_json::Value {
    json!({ "error": msg })
}
