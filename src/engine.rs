use std::path::MAIN_SEPARATOR;

pub const HOUR: u64 = 3600;
pub const DAY: u64 = 24 * HOUR;
pub const WEEK: u64 = 7 * DAY;

#[derive(Clone, Debug, PartialEq)]
pub struct DirEntry {
    pub path: String,
    pub rank: f64,
    pub last_accessed: u64,
}

impl DirEntry {
    pub fn score(&self, now: u64) -> f64 {
        let duration = now.saturating_sub(self.last_accessed);
        if duration < HOUR {
            self.rank * 4.0
        } else if duration < DAY {
            self.rank * 2.0
        } else if duration < WEEK {
            self.rank * 0.5
        } else {
            self.rank * 0.25
        }
    }
}

/// Matches keywords right-to-left (case-insensitive), requiring the last
/// keyword to match within the final path component (basename).
pub fn matches_keywords(path: &str, keywords: &[String]) -> bool {
    let (last, rest) = match keywords.split_last() {
        Some(split) => split,
        None => return true,
    };

    let trimmed = if path == "/" { path } else { path.trim_end_matches(MAIN_SEPARATOR) };
    let lower = trimmed.to_lowercase();
    let mut slice = lower.as_str();
    let last_lower = last.to_lowercase();

    match slice.rfind(&last_lower) {
        Some(idx) => {
            if slice[idx + last_lower.len()..].contains(MAIN_SEPARATOR) {
                return false;
            }
            slice = &slice[..idx];
        }
        None => return false,
    }

    for kw in rest.iter().rev() {
        let kw_lower = kw.to_lowercase();
        match slice.rfind(&kw_lower) {
            Some(idx) => slice = &slice[..idx],
            None => return false,
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frecency_tiers() {
        let now = 10_000_000;
        let e = DirEntry { path: "/a".into(), rank: 10.0, last_accessed: now - 100 };
        assert_eq!(e.score(now), 40.0);

        let e = DirEntry { path: "/a".into(), rank: 10.0, last_accessed: now - 5_000 };
        assert_eq!(e.score(now), 20.0);

        let e = DirEntry { path: "/a".into(), rank: 10.0, last_accessed: now - 200_000 };
        assert_eq!(e.score(now), 5.0);

        let e = DirEntry { path: "/a".into(), rank: 10.0, last_accessed: now - 2_000_000 };
        assert_eq!(e.score(now), 2.5);
    }

    #[test]
    fn keyword_matching_last_component() {
        let kws = vec!["foo".into(), "bar".into()];
        assert!(matches_keywords("/home/user/foo/sub/bar", &kws));
        assert!(matches_keywords("/home/user/Foo/MyBar", &kws));
        assert!(!matches_keywords("/home/user/foo/bar/baz", &kws));
        assert!(!matches_keywords("/home/user/bar/foo", &kws));
    }
}
