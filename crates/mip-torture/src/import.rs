//! MPS files as they are found in the wild, restated in the strict subset.
//!
//! The kernel refuses every file whose meaning depends on who reads it, and the
//! public instance libraries are full of such files. This module reads them under
//! one stated set of conventions, those of HiGHS, and returns an instance that the
//! kernel can write as strict text. From then on that text is the instance: every
//! solver and the kernel read it, so nothing that is judged depends on whether this
//! reading is what the file's author meant. Nothing here is trusted.
//!
//! The conventions:
//! - Fields are separated by blanks. The set name of an RHS, RANGES or BOUNDS line may be missing.
//! - The first N row is the objective; other N rows are dropped. The objective's
//!   right-hand side is the negated objective constant.
//! - A column is continuous in `[0, +inf)` unless something says otherwise. A column
//!   between integer markers that has no bound line at all is binary; with a bound
//!   line it is an integer in `[0, +inf)` except where the line says otherwise.
//! - A bound of magnitude 1e20 or more is infinite. Zero coefficients are dropped.
//! - Every name is replaced, so no name can be a keyword or a number.
//!
//! Refused: sections beyond the linear ones, semi-continuous columns, an entry or a
//! bound given twice, and a negative upper bound on a column without a lower bound,
//! which HiGHS and CPLEX read differently.

use mt_kernel::model::{Col, Instance, Row, Sense};
use mt_kernel::num::{parse_decimal, Ext, Q};
use num_traits::{Signed, Zero};
use std::collections::HashMap;

struct RowDraft {
    kind: char,
    rhs: Option<Q>,
    range: Option<Q>,
    coefs: Vec<(usize, Q)>,
}

struct ColDraft {
    integer: bool,
    cost: Option<Q>,
    lower: Option<Ext>,
    upper: Option<Ext>,
}

/// Where a row name leads.
#[derive(Clone, Copy)]
enum Target {
    Objective,
    Dropped,
    Row(usize),
}

fn number(text: &str) -> Result<Q, String> {
    parse_decimal(text).ok_or_else(|| format!("{text:?} is not a number"))
}

/// A bound as HiGHS reads it: 1e20 or more is infinite.
fn bound(text: &str) -> Result<Ext, String> {
    let negative = text.starts_with('-');
    let word = text.strip_prefix(['+', '-']).unwrap_or(text);
    let infinite = if negative { Ext::NegInf } else { Ext::PosInf };
    if word.eq_ignore_ascii_case("inf") || word.eq_ignore_ascii_case("infinity") {
        return Ok(infinite);
    }
    let value = number(text)?;
    Ok(if value.abs() >= number("1e20")? { infinite } else { Ext::Finite(value) })
}

/// The `name value` pairs of a data line whose set name may be missing.
fn pairs<'a>(tokens: &[&'a str]) -> Result<Vec<(&'a str, Q)>, String> {
    let rest = &tokens[tokens.len() % 2..];
    if rest.is_empty() {
        return Err("a data line without a name and a value".into());
    }
    rest.chunks(2).map(|pair| Ok((pair[0], number(pair[1])?))).collect()
}

fn set_once<T>(slot: &mut Option<T>, value: T, what: &str) -> Result<(), String> {
    match slot.replace(value) {
        None => Ok(()),
        Some(_) => Err(format!("{what} is given twice")),
    }
}

/// Reads `text` under the conventions above.
pub fn read(text: &str) -> Result<Instance, String> {
    let mut section = String::new();
    let mut sense = None;
    let mut offset = None;
    let mut targets: HashMap<&str, Target> = HashMap::new();
    let mut objective = false;
    let mut rows: Vec<RowDraft> = Vec::new();
    let mut cols: Vec<ColDraft> = Vec::new();
    let mut col_index: HashMap<&str, usize> = HashMap::new();
    let mut last_col = "";
    let mut in_integer_block = false;
    let mut ended = false;
    for (index, line) in text.lines().enumerate() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() || line.starts_with('*') {
            continue;
        }
        let mut step = || -> Result<(), String> {
            if ended {
                return Err("text after ENDATA".into());
            }
            let as_sense = |word: &str| match word.to_ascii_uppercase().as_str() {
                "MAX" | "MAXIMIZE" => Ok(Sense::Max),
                "MIN" | "MINIMIZE" => Ok(Sense::Min),
                other => Err(format!("unknown objective sense {other:?}")),
            };
            if !line.starts_with([' ', '\t']) {
                section = tokens[0].to_ascii_uppercase();
                match section.as_str() {
                    "NAME" | "ROWS" | "COLUMNS" | "RHS" | "RANGES" | "BOUNDS" => {}
                    "OBJSENSE" => {
                        if let Some(word) = tokens.get(1) {
                            sense = Some(as_sense(word)?);
                        }
                    }
                    "ENDATA" => ended = true,
                    other => return Err(format!("unsupported section {other:?}")),
                }
                return Ok(());
            }
            match section.as_str() {
                "OBJSENSE" => sense = Some(as_sense(tokens[0])?),
                "ROWS" => {
                    let &[kind, name] = tokens.as_slice() else {
                        return Err("expected a row type and a name".into());
                    };
                    let target = match kind.to_ascii_uppercase().as_str() {
                        "N" if !objective => {
                            objective = true;
                            Target::Objective
                        }
                        "N" => Target::Dropped,
                        kind @ ("L" | "G" | "E") => {
                            let kind = kind.chars().next().unwrap_or('E');
                            rows.push(RowDraft { kind, rhs: None, range: None, coefs: Vec::new() });
                            Target::Row(rows.len() - 1)
                        }
                        other => return Err(format!("unknown row type {other:?}")),
                    };
                    if targets.insert(name, target).is_some() {
                        return Err(format!("row {name} is declared twice"));
                    }
                }
                "COLUMNS" => {
                    if tokens.len() == 3 && tokens[1].eq_ignore_ascii_case("'MARKER'") {
                        in_integer_block = tokens[2].eq_ignore_ascii_case("'INTORG'");
                        return Ok(());
                    }
                    if tokens.len().is_multiple_of(2) {
                        return Err("expected a column and one or two name/value pairs".into());
                    }
                    let name = tokens[0];
                    if name != last_col {
                        if col_index.insert(name, cols.len()).is_some() {
                            return Err(format!("column {name} is not contiguous"));
                        }
                        cols.push(ColDraft { integer: in_integer_block, cost: None, lower: None, upper: None });
                        last_col = name;
                    }
                    let col = cols.len() - 1;
                    for (row, value) in pairs(&tokens[1..])? {
                        match *targets.get(row).ok_or_else(|| format!("unknown row {row}"))? {
                            Target::Dropped => {}
                            Target::Objective => set_once(&mut cols[col].cost, value, "an objective coefficient")?,
                            Target::Row(row) => {
                                let coefs = &mut rows[row].coefs;
                                if coefs.last().is_some_and(|(last, _)| *last == col) {
                                    return Err("a matrix coefficient is given twice".into());
                                }
                                // A zero that was written out still occupies the place, so that a second one is seen.
                                coefs.push((col, value));
                            }
                        }
                    }
                }
                "RHS" | "RANGES" => {
                    for (row, value) in pairs(&tokens)? {
                        match (*targets.get(row).ok_or_else(|| format!("unknown row {row}"))?, section.as_str()) {
                            (Target::Objective, "RHS") => set_once(&mut offset, -value, "the objective constant")?,
                            (Target::Row(row), "RHS") => set_once(&mut rows[row].rhs, value, "a right-hand side")?,
                            (Target::Row(row), _) => set_once(&mut rows[row].range, value, "a range")?,
                            _ => {}
                        }
                    }
                }
                "BOUNDS" => {
                    let kind = tokens[0].to_ascii_uppercase();
                    let valued = !matches!(kind.as_str(), "FR" | "MI" | "PL" | "BV");
                    // With a set name the column is the third field; without one, the second.
                    let at = match (tokens.len(), valued) {
                        (4, _) | (3, false) => 2,
                        (3, true) | (2, false) => 1,
                        _ => return Err("expected a bound type, a column and at most one value".into()),
                    };
                    let col = &mut cols[*col_index.get(tokens[at]).ok_or_else(|| format!("unknown column {}", tokens[at]))?];
                    let value = || tokens.get(at + 1).map(|text| bound(text)).unwrap_or(Err("this bound needs a value".into()));
                    let zero = || Ext::Finite(Q::zero());
                    let (lower, upper) = match kind.as_str() {
                        "LO" | "LI" => (Some(value()?), None),
                        "UP" | "UI" => (None, Some(value()?)),
                        "FX" => (Some(value()?), Some(value()?)),
                        "FR" => (Some(Ext::NegInf), Some(Ext::PosInf)),
                        "MI" => (Some(Ext::NegInf), None),
                        "PL" => (None, Some(Ext::PosInf)),
                        "BV" => (Some(zero()), Some(Ext::Finite(Q::from_integer(1.into())))),
                        other => return Err(format!("unsupported bound type {other:?}")),
                    };
                    col.integer |= matches!(kind.as_str(), "LI" | "UI" | "BV");
                    if let Some(lower) = lower {
                        set_once(&mut col.lower, lower, "a lower bound")?;
                    }
                    if let Some(upper) = upper {
                        set_once(&mut col.upper, upper, "an upper bound")?;
                    }
                }
                _ => return Err("data outside a section".into()),
            }
            Ok(())
        };
        step().map_err(|message| format!("line {}: {message}", index + 1))?;
    }
    if !ended {
        return Err("missing ENDATA".into());
    }
    if !objective {
        return Err("missing objective row".into());
    }

    let fin = Ext::Finite;
    let mut out_rows = Vec::with_capacity(rows.len());
    for (index, row) in rows.into_iter().enumerate() {
        let rhs = row.rhs.unwrap_or_else(Q::zero);
        let (lower, upper) = match (row.kind, row.range) {
            ('L', None) => (Ext::NegInf, fin(rhs)),
            ('G', None) => (fin(rhs), Ext::PosInf),
            ('L', Some(range)) => (fin(&rhs - range.abs()), fin(rhs)),
            ('G', Some(range)) => (fin(rhs.clone()), fin(rhs + range.abs())),
            (_, Some(range)) if range.is_negative() => (fin(&rhs + range), fin(rhs)),
            (_, Some(range)) => (fin(rhs.clone()), fin(rhs + range)),
            (_, None) => (fin(rhs.clone()), fin(rhs)),
        };
        let coefs = row.coefs.into_iter().filter(|(_, coef)| !coef.is_zero()).collect();
        out_rows.push(Row { name: format!("r{index}"), lower, upper, coefs });
    }
    let mut out_cols = Vec::with_capacity(cols.len());
    for (index, col) in cols.into_iter().enumerate() {
        let (lower, upper) = match (col.lower, col.upper) {
            (None, None) if col.integer => (fin(Q::zero()), fin(Q::from_integer(1.into()))),
            (None, Some(Ext::Finite(upper))) if upper.is_negative() => {
                return Err(format!("column {index} has a negative upper bound and no lower bound"));
            }
            (lower, upper) => (lower.unwrap_or_else(|| fin(Q::zero())), upper.unwrap_or(Ext::PosInf)),
        };
        let cost = col.cost.unwrap_or_else(Q::zero);
        out_cols.push(Col { name: format!("c{index}"), lower, upper, integer: col.integer, cost });
    }
    let instance = Instance {
        name: "m".into(),
        objective_name: "obj".into(),
        sense: sense.unwrap_or(Sense::Min),
        offset: offset.unwrap_or_else(Q::zero),
        cols: out_cols,
        rows: out_rows,
    };
    instance.validate()?;
    Ok(instance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mt_kernel::mps;

    /// Everything the strict reader refuses and this one reads, in one file.
    const WILD: &str = "\
NAME          a model with a long name
* a comment
ROWS
 N  COST
 N  SPARE
 L  LIM.1
 G  LIM[2]
 E  MYEQN
COLUMNS
    MARKER                 'MARKER'                 'INTORG'
    X.1       COST         1.0   LIM.1        1.0
    X.1       LIM[2]       1.0   SPARE        9
    Y#2       COST         2.0   LIM.1        1.0
    Y#2       MYEQN       -1.0
    W         COST         -1    LIM[2]       0
    V         LIM[2]       1
    MARKER                 'MARKER'                 'INTEND'
    Z3        COST         -1.0  MYEQN        1.0
    U         MYEQN        1e0
    T         LIM.1        1
RHS
    COST      -2.5
    LIM.1     4.0   LIM[2]    1.0
    RHS       MYEQN     7.0
RANGES
    LIM.1     2.5
    RNG       MYEQN     -3
BOUNDS
 UP BND       X.1       4.0
 LO Y#2       -1
 UI BND       Z3        1e30
 MI BND       U
 UP BND       U         -2
 FX T         0.5
ENDATA
";

    /// The same instance as the conventions above read it, in the strict subset.
    const STRICT: &str = "\
NAME m
OBJSENSE
    MIN
ROWS
 N obj
 L r0
 G r1
 E r2
COLUMNS
 MARKER 'MARKER' 'INTORG'
 c0 obj 1
 c0 r0 1
 c0 r1 1
 c1 obj 2
 c1 r0 1
 c1 r2 -1
 c2 obj -1
 c3 r1 1
 c4 obj -1
 c4 r2 1
 MARKER 'MARKER' 'INTEND'
 c5 r2 1
 c6 r0 1
RHS
 RHS obj -2.5
 RHS r0 4
 RHS r1 1
 RHS r2 7
RANGES
 RNG r0 2.5
 RNG r2 -3
BOUNDS
 LO BND c0 0
 UP BND c0 4
 LO BND c1 -1
 PL BND c1
 LO BND c2 0
 UP BND c2 1
 LO BND c3 0
 UP BND c3 1
 LO BND c4 0
 PL BND c4
 MI BND c5
 UP BND c5 -2
 FX BND c6 0.5
ENDATA
";

    #[test]
    fn a_wild_file_is_read_by_the_stated_conventions() {
        assert!(mps::parse(WILD).is_err());
        let instance = read(WILD).unwrap();
        assert_eq!(instance, mps::parse(STRICT).unwrap());
        // What was read can be written, and the strict text reads back as the same instance.
        assert_eq!(mps::parse(&mps::write(&instance).unwrap()).unwrap(), instance);
        // A strict file means the same to both readers, names apart.
        assert_eq!(read(STRICT).unwrap(), instance);
    }

    #[test]
    fn what_readers_disagree_on_beyond_the_conventions_is_refused() {
        let with = |from: &str, to: &str| {
            assert!(WILD.contains(from), "{from:?}");
            read(&WILD.replace(from, to))
        };
        // A negative upper bound without a lower bound: zero to HiGHS, minus infinity to CPLEX.
        assert!(with(" MI BND       U\n", "").is_err());
        assert!(with(" UP BND       U         -2\n", " UP BND       U         2\n").is_ok());
        assert!(with(" FX T         0.5\n", " SC T         0.5\n").is_err());
        assert!(with(" FX T         0.5\n", " FX T         0.5\n LO T         0\n").is_err());
        assert!(with("    V         LIM[2]       1\n", "    V         LIM[2]       1\n    V         LIM[2]       1\n").is_err());
        assert!(with("    V         LIM[2]       1\n", "    V         LIM[2]       1\n    X.1       MYEQN        1\n").is_err());
        assert!(with("    V         LIM[2]       1\n", "    V         NOROW        1\n").is_err());
        assert!(with("RANGES\n", "SOS\n").is_err());
        assert!(with("ENDATA\n", "").is_err());
        assert!(with(" N  COST\n", " L  COST\n").is_ok());
        assert!(with(" N  COST\n N  SPARE\n", " L  COST\n L  SPARE\n").is_err());
    }
}
