use chrono::{DateTime, TimeDelta, Utc};

pub fn has_passed(
    timestamp: Option<String>,
    duration: TimeDelta,
) -> Result<bool, chrono::ParseError> {
    let Some(timestamp) = timestamp else {
        return Ok(true);
    };

    let timestamp = timestamp.parse::<DateTime<Utc>>()?;

    Ok(Utc::now() - timestamp >= duration)
}
