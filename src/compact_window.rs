const ENV_VARS: [&str; 2] = [
    "CC_STATUSLINE_COMPACT_WINDOW",
    "CLAUDE_CODE_AUTO_COMPACT_WINDOW",
];

/// Token count with an optional `k`/`M` suffix, e.g. `400k`, `1M`, `1.5M`, `400000`.
pub fn parse(s: &str) -> Option<u64> {
    let s = s.trim();
    let (num, mult) = match s.chars().last()? {
        'k' | 'K' => (&s[..s.len() - 1], 1_000.0),
        'm' | 'M' => (&s[..s.len() - 1], 1_000_000.0),
        _ => (s, 1.0),
    };
    let n: f64 = num.trim().parse().ok()?;
    (n.is_finite() && n > 0.0).then(|| (n * mult).round() as u64)
}

/// The flag value, else the first parsable env var.
pub fn resolve(flag: Option<u64>) -> Option<u64> {
    flag.or_else(|| {
        ENV_VARS
            .iter()
            .find_map(|key| std::env::var(key).ok().as_deref().and_then(parse))
    })
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn parses_suffixes_and_plain_numbers() {
        assert_eq!(parse("400k"), Some(400_000));
        assert_eq!(parse("400K"), Some(400_000));
        assert_eq!(parse("1M"), Some(1_000_000));
        assert_eq!(parse("1.5m"), Some(1_500_000));
        assert_eq!(parse(" 250000 "), Some(250_000));
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("k"), None);
        assert_eq!(parse("abc"), None);
        assert_eq!(parse("0"), None);
        assert_eq!(parse("-5k"), None);
    }
}
