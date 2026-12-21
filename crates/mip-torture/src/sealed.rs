//! The models no run may use without `--look`: benchmark files, Mittelmann's tables and
//! the holdouts. A solver tuned on one of them would be measured on what it was tuned
//! for. Only the name of a file is checked, so a renamed copy gets through.

const BANNED: &str = include_str!("../../../batteries/banned.txt");
const HOLDOUT_STEMS: &str = include_str!("../../../batteries/holdout-stems.txt");

/// The entries of a list: one a line, but for empty lines and those of `#`.
fn entries(list: &'static str) -> impl Iterator<Item = String> {
    list.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).map(str::to_lowercase)
}

/// The names among `names` that are banned, or of a holdout family.
pub fn sealed(names: &[String]) -> Vec<&str> {
    let banned: Vec<String> = entries(BANNED).collect();
    let stems: Vec<String> = entries(HOLDOUT_STEMS).collect();
    let held = |name: &&str| {
        let name = name.to_lowercase();
        banned.contains(&name) || stems.iter().any(|stem| name.starts_with(stem))
    };
    names.iter().map(String::as_str).filter(held).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_banned_name_in_any_case_and_a_holdout_family_are_sealed_and_their_siblings_are_not() {
        let names = ["P200X1188C", "stormg2_1000", "Satellites3-25", "p200x1188", "xsatellites", "#", ""].map(String::from);
        assert_eq!(sealed(&names), ["P200X1188C", "stormg2_1000", "Satellites3-25"]);
    }
}
