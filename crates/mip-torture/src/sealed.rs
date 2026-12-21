//! The models no run may use without `--look`: benchmark files, Mittelmann's tables, the
//! holdouts, and the long-wide set that acceptance verdicts are read on. A solver tuned on
//! one of them would be measured on what it was tuned for. Only the name of a file is
//! checked, so a renamed copy gets through.

const BANNED: &str = include_str!("../../../batteries/banned.txt");
const HOLDOUT_STEMS: &str = include_str!("../../../batteries/holdout-stems.txt");
/// Each name is followed by the hash of its archive.
const LONG_WIDE: &str = include_str!("../../../batteries/long-wide.txt");

/// The entries of a list: one a line, but for empty lines and those of `#`.
fn entries(list: &'static str) -> impl Iterator<Item = String> {
    list.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).map(str::to_lowercase)
}

/// The names among `names` that are banned, of a holdout family, or in the long-wide set.
pub fn sealed(names: &[String]) -> Vec<&str> {
    let banned: Vec<String> = entries(BANNED).collect();
    let stems: Vec<String> = entries(HOLDOUT_STEMS).collect();
    let wide: Vec<String> = entries(LONG_WIDE).filter_map(|line| Some(line.split_whitespace().next()?.to_string())).collect();
    let held = |name: &&str| {
        let name = name.to_lowercase();
        banned.contains(&name) || wide.contains(&name) || stems.iter().any(|stem| name.starts_with(stem))
    };
    names.iter().map(String::as_str).filter(held).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_banned_name_a_holdout_family_and_a_long_wide_model_are_sealed_and_their_siblings_are_not() {
        let names = ["P200X1188C", "stormg2_1000", "Satellites3-25", "SP98ir", "p200x1188", "sp98i", "xsatellites", "#", ""]
            .map(String::from);
        assert_eq!(sealed(&names), ["P200X1188C", "stormg2_1000", "Satellites3-25", "SP98ir"]);
    }
}
