use crate::bar::{plain_bar, threshold_bar};
use crate::input::ContextWindow;

const EXCEEDS_THRESHOLD_TOKENS: f64 = 200_000.0;

fn threshold_percent(context_window: &ContextWindow) -> Option<f64> {
    let size = context_window.context_window_size? as f64;
    if size <= 0.0 {
        return None;
    }
    Some(EXCEEDS_THRESHOLD_TOKENS / size * 100.0)
}

// The 200k threshold red follows Claude Code's `exceeds_200k_tokens` flag, not a
// locally computed boundary — if the backend stops sending/setting it, the bar
// stops reddening (consistent with the flag-driven used-token number). Without
// the flag, threshold = 100% so no cell is ever over-curve → neutral fill.
pub fn context_bar_smart(context_window: &ContextWindow, exceeds: bool) -> Option<String> {
    let percent = used_percent_or_zero(context_window)?;
    let threshold = if exceeds {
        threshold_percent(context_window).unwrap_or(100.0)
    } else {
        100.0
    };
    Some(format!("[{}]", threshold_bar(percent, threshold)))
}

pub fn context_bar_usable_smart(
    context_window: &ContextWindow,
    exceeds: bool,
    compact_window: Option<u64>,
) -> Option<String> {
    let percent = used_percent_usable(context_window, compact_window)?;
    let threshold = if exceeds {
        let size = context_window.context_window_size?;
        let ratio = usable_ratio(size, compact_window);
        threshold_percent(context_window)
            .map(|t| (t / ratio).min(100.0))
            .unwrap_or(100.0)
    } else {
        100.0
    };
    Some(format!("[{}]", threshold_bar(percent, threshold)))
}

pub fn current_usage_sum(context_window: &ContextWindow) -> Option<u64> {
    let cu = context_window.current_usage.as_ref()?;
    Some(
        cu.input_tokens.unwrap_or(0)
            + cu.output_tokens.unwrap_or(0)
            + cu.cache_creation_input_tokens.unwrap_or(0)
            + cu.cache_read_input_tokens.unwrap_or(0),
    )
}

pub fn tokens_used(context_window: &ContextWindow) -> Option<u64> {
    let size = context_window.context_window_size?;
    if let Some(used) = current_usage_sum(context_window) {
        return Some(used);
    }
    let percent = context_window.used_percentage.unwrap_or(0.0);
    Some(((size as f64) * percent / 100.0).round() as u64)
}

pub fn used_percent_or_zero(context_window: &ContextWindow) -> Option<f64> {
    let size = context_window.context_window_size?;
    if size == 0 {
        return Some(0.0);
    }
    if let Some(used) = current_usage_sum(context_window) {
        return Some((used as f64) / (size as f64) * 100.0);
    }
    Some(context_window.used_percentage.unwrap_or(0.0))
}

pub fn format_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        let m = n as f64 / 1_000_000.0;
        if m >= 10.0 {
            format!("{:.0}M", m)
        } else {
            format!("{:.1}M", m)
        }
    } else if n >= 1_000 {
        format!("{}k", (n as f64 / 1_000.0).round() as u64)
    } else {
        n.to_string()
    }
}

pub fn tokens_pair(context_window: &ContextWindow) -> Option<String> {
    let used = tokens_used(context_window)?;
    let size = context_window.context_window_size?;
    Some(format!("{}/{}", format_tokens(used), format_tokens(size)))
}

pub fn tokens_used_str(context_window: &ContextWindow) -> Option<String> {
    tokens_used(context_window).map(format_tokens)
}

pub fn tokens_max_str(context_window: &ContextWindow) -> Option<String> {
    context_window.context_window_size.map(format_tokens)
}

pub fn context_bar(context_window: &ContextWindow) -> Option<String> {
    let percent = used_percent_or_zero(context_window)?;
    Some(format!("[{}]", plain_bar(percent)))
}

// Claude Code auto-compacts a constant ~33k below the window, regardless of window
// size: a 20k output reserve plus a 13k auto-compact buffer. Confirmed on 1M
// sessions, whose context peaks at ~967k before compacting (ratio ≈0.967); a 200k
// window gets 167k (ratio 0.835). So usable = (size - 33k) / size, not a fixed
// per-tier ratio. A lowered auto-compact window (`/autocompact`) keeps the same
// reserve inside it.
const USABLE_RESERVE_TOKENS: u64 = 33_000;

// Since Claude Code 2.1.334 the auto setting compacts most 1M models at ~400k. A
// conversation resumed when already past that keeps the full window until it
// compacts; it shows up as a segment never seen at or below the 400k usable point.
// A system prompt over ~180k also keeps 1M but isn't detectable from the input.
const LARGE_WINDOW_TOKENS: u64 = 1_000_000;
const LARGE_WINDOW_DEFAULT_COMPACT: u64 = 400_000;

/// The auto-compact window when none is configured; `None` means the full window.
/// `segment_low` is the lowest usage seen since the conversation last compacted.
pub fn default_compact_window(size: u64, segment_low: u64) -> Option<u64> {
    let resumed_past = segment_low > usable_max(size, Some(LARGE_WINDOW_DEFAULT_COMPACT));
    (size >= LARGE_WINDOW_TOKENS && !resumed_past).then_some(LARGE_WINDOW_DEFAULT_COMPACT)
}

/// Usable tokens before auto-compact; `compact_window` of `None` means the full window.
pub fn usable_max(size: u64, compact_window: Option<u64>) -> u64 {
    let window = compact_window.map_or(size, |w| w.min(size));
    window.saturating_sub(USABLE_RESERVE_TOKENS).max(1)
}

pub fn usable_ratio(size: u64, compact_window: Option<u64>) -> f64 {
    if size == 0 {
        return 1.0;
    }
    usable_max(size, compact_window) as f64 / size as f64
}

pub fn used_percent_usable(
    context_window: &ContextWindow,
    compact_window: Option<u64>,
) -> Option<f64> {
    let percent = used_percent_or_zero(context_window)?;
    let size = context_window.context_window_size?;
    Some(percent / usable_ratio(size, compact_window))
}

pub fn context_bar_usable(
    context_window: &ContextWindow,
    compact_window: Option<u64>,
) -> Option<String> {
    let percent = used_percent_usable(context_window, compact_window)?;
    Some(format!("[{}]", plain_bar(percent)))
}

pub fn tokens_usable_max(
    context_window: &ContextWindow,
    compact_window: Option<u64>,
) -> Option<u64> {
    let size = context_window.context_window_size?;
    Some(usable_max(size, compact_window))
}

pub fn tokens_pair_usable(
    context_window: &ContextWindow,
    compact_window: Option<u64>,
) -> Option<String> {
    let used = tokens_used(context_window)?;
    let max = tokens_usable_max(context_window, compact_window)?;
    Some(format!("{}/{}", format_tokens(used), format_tokens(max)))
}

pub fn context_composite(context_window: &ContextWindow) -> Option<String> {
    let percent = used_percent_or_zero(context_window)?;
    let bar = context_bar(context_window)?;
    let pair = tokens_pair(context_window).unwrap_or_default();
    Some(format!("{} {} ({:.0}%)", bar, pair, percent))
}

pub fn context_composite_usable(
    context_window: &ContextWindow,
    exceeds: bool,
    compact_window: Option<u64>,
) -> Option<String> {
    let percent = used_percent_usable(context_window, compact_window)?;
    let bar = context_bar_usable_smart(context_window, exceeds, compact_window)?;
    let pair = tokens_pair_usable(context_window, compact_window).unwrap_or_default();
    Some(format!("{} {} ({:.0}%)", bar, pair, percent))
}
