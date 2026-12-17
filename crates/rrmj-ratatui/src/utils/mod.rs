mod timers;

#[cfg(test)]
mod tests;

pub use timers::*;

/// Seconds since the Unix epoch, as text: a recording's `created_at` and `updated_at`.
pub fn unix_timestamp_string() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".into())
}
