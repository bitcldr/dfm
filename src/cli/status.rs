//! `dfm status` — show the most recently applied profiles and when.

use jiff::{Timestamp, tz::TimeZone};

use crate::state;

use super::Ctx;
use super::profiles::CliResult;

/// Run `dfm status`.
pub fn run(ctx: &mut Ctx) -> CliResult {
    let Some(s) = state::load()? else {
        ctx.io
            .status_empty("no profiles have been applied on this machine yet");
        return Ok(());
    };

    let path = state::path()?;
    ctx.io
        .status_line("State file:  ", &path.display().to_string());
    ctx.io
        .status_line("Last applied:", &s.last_applied.join(" "));
    let local_offset = TimeZone::system().to_offset(s.applied_at);
    ctx.io.status_line_with_meta(
        "Applied at:  ",
        &s.applied_at.display_with_offset(local_offset).to_string(),
        &format!("({} ago)", human_since(s.applied_at)),
    );
    ctx.io
        .status_line("Links:       ", &s.links.len().to_string());

    Ok(())
}

/// A coarse human-readable age like "3h" or "2d". Deliberately coarse — status
/// is glanceable, not a stopwatch.
fn human_since(t: Timestamp) -> String {
    let secs = Timestamp::now().duration_since(t).as_secs().max(0);
    match secs {
        s if s < 60 => "just now".to_string(),
        s if s < 3600 => format!("{}m", s / 60),
        s if s < 86400 => format!("{}h", s / 3600),
        s => format!("{}d", s / 86400),
    }
}
