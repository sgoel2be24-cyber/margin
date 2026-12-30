/// "v0.4.0" or "0.4" as numbers. None for anything else, so an odd release name is never taken for an update.
fn parts(s: &str) -> Option<[u64; 3]> {
    let mut out = [0; 3];
    let mut n = 0;
    for p in s.trim().trim_start_matches('v').split('.') {
        *out.get_mut(n)? = p.parse().ok()?;
        n += 1;
    }
    Some(out)
}

/// Whether release `tag` is later than the version `now`.
pub fn newer(tag: &str, now: &str) -> bool {
    matches!((parts(tag), parts(now)), (Some(a), Some(b)) if a > b)
}
