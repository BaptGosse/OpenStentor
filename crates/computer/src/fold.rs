//! The rule for long lists of applications: the ones that play come first, and silent ones fold away
//! behind a single line once there are more than a few. One place, so every list behaves the same.

/// Silent applications shown without folding; beyond this, they fold.
pub const SILENT_SHOWN: usize = 2;

/// Puts what plays first, then orders by name without regard to case. The order inside each group
/// is stable between two calls.
pub fn playing_first<T>(items: &mut [T], active: impl Fn(&T) -> bool, name: impl Fn(&T) -> String) {
    items.sort_by_cached_key(|item| (!active(item), name(item).to_lowercase()));
}

/// What a group of applications does with its silent ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Folding {
    /// Silent applications in the group.
    pub silent: usize,
    /// There are enough of them to fold behind a line, and nothing narrows the list.
    pub foldable: bool,
    /// They are hidden now.
    pub folded: bool,
}

/// `unfolded` is what the person chose for this group; `filtering` shows every match instead.
pub fn folding(silent: usize, unfolded: bool, filtering: bool) -> Folding {
    let foldable = !filtering && silent > SILENT_SHOWN;
    Folding { silent, foldable, folded: foldable && !unfolded }
}

/// Whether a name answers a search; the needle is already lower case, and empty matches everything.
pub fn matches(name: &str, needle: &str) -> bool {
    needle.is_empty() || name.to_lowercase().contains(needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_plays_comes_first_then_names_in_order() {
        let mut apps = vec![("zen", false), ("Chrome", true), ("amp", false), ("Vlc", true)];
        playing_first(&mut apps, |a| a.1, |a| a.0.to_string());
        let names: Vec<_> = apps.iter().map(|a| a.0).collect();
        assert_eq!(names, ["Chrome", "Vlc", "amp", "zen"]);
    }

    #[test]
    fn two_silent_applications_stay_visible_and_three_fold() {
        assert!(!folding(2, false, false).folded);
        assert!(folding(3, false, false).folded);
        assert!(!folding(3, true, false).folded);
        assert!(folding(3, true, false).foldable);
    }

    #[test]
    fn a_search_shows_every_match_unfolded() {
        let f = folding(9, false, true);
        assert!(!f.foldable && !f.folded);
    }

    #[test]
    fn a_search_ignores_case_and_empty_matches_all() {
        assert!(matches("Google Chrome", "chrom"));
        assert!(matches("anything", ""));
        assert!(!matches("Zen", "chrom"));
    }
}
