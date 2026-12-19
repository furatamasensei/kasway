use std::fmt::Write;

use serde_json::Value;
use sha2::{Digest, Sha256};

/// JSON with object keys sorted at every depth: the bytes wallets sign and hash.
pub fn json(value: &Value) -> String {
    let mut output = String::new();
    write_value(value, &mut output);

    output
}

/// The SHA-256 hash of a value's canonical JSON, as hex.
pub fn hash(value: &Value) -> String {
    sha256(json(value))
}

pub fn sha256(bytes: impl AsRef<[u8]>) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn write_value(value: &Value, output: &mut String) {
    match value {
        Value::Object(map) => {
            // Laravel keeps insertion order in JSON maps, so sort here instead of relying on the map.
            let mut entries: Vec<_> = map.iter().collect();
            entries.sort_unstable_by_key(|(key, _)| *key);

            output.push('{');
            for (index, (key, value)) in entries.into_iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                let _ = write!(output, "{}:", Value::from(key.as_str()));
                write_value(value, output);
            }
            output.push('}');
        }
        Value::Array(items) => {
            output.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_value(item, output);
            }
            output.push(']');
        }
        scalar => {
            let _ = write!(output, "{scalar}");
        }
    }
}
