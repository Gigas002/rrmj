#[cfg(test)]
mod tests;

/// Whole seconds since the Unix epoch; 0 on a clock set before it.
pub fn unix_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// [`unix_seconds`] as text: a recording's `created_at` and `updated_at`.
pub fn unix_timestamp_string() -> String {
    unix_seconds().to_string()
}
