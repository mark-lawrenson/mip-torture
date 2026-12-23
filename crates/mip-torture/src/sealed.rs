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

/// The names in a list of models, one a line, that any run may use, in the order given. A line may be
/// a name, a file name or a URL. Whoever downloads models asks this first, so that no script needs a
/// filter of its own.
pub fn permitted(list: &str) -> Vec<String> {
    let names: Vec<String> = list.lines().map(name).filter(|name| !name.is_empty()).map(String::from).collect();
    let held = sealed(&names);
    names.iter().filter(|name| !held.contains(&name.as_str())).cloned().collect()
}

/// The name of a model, as the lists have it, from the name, path or URL of its file.
fn name(line: &str) -> &str {
    let file = line.trim().rsplit('/').next().unwrap_or_default();
    [".gz", ".mps"].iter().fold(file, |rest, end| match rest.len().checked_sub(end.len()) {
        Some(at) if rest.is_char_boundary(at) && rest[at..].eq_ignore_ascii_case(end) => &rest[..at],
        _ => rest,
    })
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

    #[test]
    fn a_list_loses_its_sealed_models_however_their_files_are_written() {
        // In each group a banned name, a member of a holdout family, a long-wide name, and one that is free.
        let list = "p200x1188c\nsatellites3-25\nsp98ir\nflugpl\n\n\
                    P200x1188c.mps.gz\nreblock166.mps.gz\nsp98ir.MPS\r\nnoswot.mps.gz\n\
                    https://miplib.zib.de/WebData/instances/p200x1188c.mps.gz\n./satellites3-25.mps\n/a/sp98ir.mps\n b/qiu.mps \n";
        assert_eq!(permitted(list), ["flugpl", "noswot", "qiu"]);
        assert!(permitted("").is_empty());
    }
}
