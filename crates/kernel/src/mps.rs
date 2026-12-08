//! Reading and writing a strict subset of free-format MPS.
//!
//! The MPS text is the specification of an instance: each decimal literal stands for
//! its exact rational value. The writer states the sense and both bounds of every
//! column explicitly, and the reader refuses any file whose meaning differs between
//! MPS dialects, so that every solver and the kernel read the same mathematics.

use crate::model::{Col, Instance, Row, Sense};
use crate::num::{parse_decimal, to_decimal, Ext, Q};
use num_traits::{Signed, Zero};
use std::collections::HashMap;
use std::fmt::Write as _;

pub fn write(instance: &Instance) -> Result<String, String> {
    instance.validate()?;
    let decimal = |value: &Q| to_decimal(value).ok_or_else(|| format!("{value} has no finite decimal expansion"));
    let mut out = String::new();
    let objective = &instance.objective_name;
    // Writing to a String cannot fail.
    let _ = writeln!(out, "NAME {}\nOBJSENSE", instance.name);
    out.push_str(match instance.sense {
        Sense::Min => "    MIN\nROWS\n",
        Sense::Max => "    MAX\nROWS\n",
    });
    let _ = writeln!(out, " N {objective}");
    let mut rhs = String::new();
    let mut ranges = String::new();
    if !instance.offset.is_zero() {
        let _ = writeln!(rhs, " RHS {objective} {}", decimal(&-&instance.offset)?);
    }
    for row in &instance.rows {
        let (kind, side, range) = match (&row.lower, &row.upper) {
            (Ext::Finite(lower), Ext::Finite(upper)) if lower == upper => ('E', lower, None),
            (Ext::Finite(lower), Ext::Finite(upper)) => ('L', upper, Some(upper - lower)),
            (Ext::NegInf, Ext::Finite(upper)) => ('L', upper, None),
            (Ext::Finite(lower), Ext::PosInf) => ('G', lower, None),
            _ => return Err(format!("row {} cannot be written", row.name)),
        };
        let _ = writeln!(out, " {kind} {}", row.name);
        let _ = writeln!(rhs, " RHS {} {}", row.name, decimal(side)?);
        if let Some(range) = range {
            let _ = writeln!(ranges, " RNG {} {}", row.name, decimal(&range)?);
        }
    }

    let mut by_col: Vec<Vec<(&str, &Q)>> = vec![Vec::new(); instance.cols.len()];
    for row in &instance.rows {
        for (col, coef) in &row.coefs {
            by_col[*col].push((&row.name, coef));
        }
    }
    out.push_str("COLUMNS\n");
    let mut bounds = String::new();
    let mut in_integer_block = false;
    for (col, entries) in instance.cols.iter().zip(&by_col) {
        if col.integer != in_integer_block {
            in_integer_block = col.integer;
            let _ = writeln!(out, " MARKER 'MARKER' '{}'", if col.integer { "INTORG" } else { "INTEND" });
        }
        if !col.cost.is_zero() || entries.is_empty() {
            let _ = writeln!(out, " {} {objective} {}", col.name, decimal(&col.cost)?);
        }
        for (row, coef) in entries {
            let _ = writeln!(out, " {} {row} {}", col.name, decimal(coef)?);
        }
        match (&col.lower, &col.upper) {
            (Ext::Finite(lower), Ext::Finite(upper)) if lower == upper => {
                let _ = writeln!(bounds, " FX BND {} {}", col.name, decimal(lower)?);
            }
            (Ext::NegInf, Ext::PosInf) => {
                let _ = writeln!(bounds, " FR BND {}", col.name);
            }
            (lower, upper) => {
                // The lower bound goes first: some readers change it when they meet a negative upper bound.
                match lower {
                    Ext::Finite(lower) => writeln!(bounds, " LO BND {} {}", col.name, decimal(lower)?),
                    _ => writeln!(bounds, " MI BND {}", col.name),
                }
                .ok();
                match upper {
                    Ext::Finite(upper) => writeln!(bounds, " UP BND {} {}", col.name, decimal(upper)?),
                    _ => writeln!(bounds, " PL BND {}", col.name),
                }
                .ok();
            }
        }
    }
    if in_integer_block {
        out.push_str(" MARKER 'MARKER' 'INTEND'\n");
    }
    out.push_str("RHS\n");
    out.push_str(&rhs);
    if !ranges.is_empty() {
        out.push_str("RANGES\n");
        out.push_str(&ranges);
    }
    out.push_str("BOUNDS\n");
    out.push_str(&bounds);
    out.push_str("ENDATA\n");
    Ok(out)
}

pub fn parse(text: &str) -> Result<Instance, String> {
    let mut parser = Parser::default();
    for (index, line) in text.lines().enumerate() {
        parser.line(line).map_err(|message| format!("line {}: {message}", index + 1))?;
    }
    parser.finish()
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Section {
    #[default]
    Start,
    ObjSense,
    Rows,
    Columns,
    Rhs,
    Ranges,
    Bounds,
    End,
}

struct RowDraft {
    name: String,
    kind: char,
    rhs: Option<Q>,
    range: Option<Q>,
    coefs: Vec<(usize, Q)>,
}

struct ColDraft {
    name: String,
    integer: bool,
    cost: Option<Q>,
    lower: Option<Ext>,
    upper: Option<Ext>,
}

#[derive(Default)]
struct Parser {
    section: Section,
    name: Option<String>,
    sense: Option<Sense>,
    objective: Option<String>,
    offset: Option<Q>,
    rows: Vec<RowDraft>,
    row_index: HashMap<String, usize>,
    cols: Vec<ColDraft>,
    col_index: HashMap<String, usize>,
    in_integer_block: bool,
}

fn number(text: &str) -> Result<Q, String> {
    parse_decimal(text).ok_or_else(|| format!("{text:?} is not a decimal number"))
}

fn set_once<T>(slot: &mut Option<T>, value: T, what: &str) -> Result<(), String> {
    match slot.replace(value) {
        None => Ok(()),
        Some(_) => Err(format!("{what} is given twice")),
    }
}

/// The `name value` pairs of a data line that starts with `lead` other fields.
fn pairs<'a>(tokens: &[&'a str], lead: usize) -> Result<Vec<(&'a str, Q)>, String> {
    let rest = &tokens[lead.min(tokens.len())..];
    if rest.is_empty() || rest.len() > 4 || !rest.len().is_multiple_of(2) {
        return Err(format!("expected {lead} leading field(s) and one or two name/value pairs"));
    }
    rest.chunks(2).map(|pair| Ok((pair[0], number(pair[1])?))).collect()
}

impl Parser {
    fn line(&mut self, line: &str) -> Result<(), String> {
        if line.trim().is_empty() || line.starts_with('*') {
            return Ok(());
        }
        if self.section == Section::End {
            return Err("text after ENDATA".into());
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if !line.starts_with([' ', '\t']) {
            return self.header(&tokens);
        }
        match self.section {
            Section::Start | Section::End => Err("data outside a section".into()),
            Section::ObjSense if tokens.len() == 1 => self.objsense(tokens[0]),
            Section::ObjSense => Err("expected MAX or MIN".into()),
            Section::Rows => self.row(&tokens),
            Section::Columns => self.column(&tokens),
            Section::Rhs => self.rhs(&tokens),
            Section::Ranges => self.range(&tokens),
            Section::Bounds => self.bound(&tokens),
        }
    }

    fn header(&mut self, tokens: &[&str]) -> Result<(), String> {
        if self.in_integer_block {
            return Err("integer marker block is not closed".into());
        }
        let section = match tokens[0] {
            "NAME" if tokens.len() == 2 => {
                set_once(&mut self.name, tokens[1].to_string(), "NAME")?;
                Section::Start
            }
            "OBJSENSE" if tokens.len() <= 2 => {
                if let Some(sense) = tokens.get(1) {
                    self.objsense(sense)?;
                }
                Section::ObjSense
            }
            "ROWS" => Section::Rows,
            "COLUMNS" => Section::Columns,
            "RHS" => Section::Rhs,
            "RANGES" => Section::Ranges,
            "BOUNDS" => Section::Bounds,
            "ENDATA" => Section::End,
            other => return Err(format!("unsupported section {other:?}")),
        };
        if section != Section::Start && section != Section::ObjSense && tokens.len() != 1 {
            return Err("unexpected text after a section name".into());
        }
        self.section = section;
        Ok(())
    }

    fn objsense(&mut self, text: &str) -> Result<(), String> {
        let sense = match text {
            "MAX" | "MAXIMIZE" => Sense::Max,
            "MIN" | "MINIMIZE" => Sense::Min,
            other => return Err(format!("unknown objective sense {other:?}")),
        };
        set_once(&mut self.sense, sense, "the objective sense")
    }

    fn row(&mut self, tokens: &[&str]) -> Result<(), String> {
        let &[kind, name] = tokens else {
            return Err("expected a row type and a name".into());
        };
        if self.row_index.contains_key(name) || self.objective.as_deref() == Some(name) {
            return Err(format!("row {name} is declared twice"));
        }
        match kind {
            "N" => set_once(&mut self.objective, name.to_string(), "an objective row (free rows are unsupported)"),
            "L" | "G" | "E" => {
                self.row_index.insert(name.to_string(), self.rows.len());
                let kind = kind.chars().next().unwrap_or('E');
                self.rows.push(RowDraft { name: name.to_string(), kind, rhs: None, range: None, coefs: Vec::new() });
                Ok(())
            }
            other => Err(format!("unknown row type {other:?}")),
        }
    }

    fn column(&mut self, tokens: &[&str]) -> Result<(), String> {
        if tokens.len() == 3 && tokens[1] == "'MARKER'" {
            let open = match tokens[2] {
                "'INTORG'" => true,
                "'INTEND'" => false,
                other => return Err(format!("unknown marker {other:?}")),
            };
            if open == self.in_integer_block {
                return Err("integer markers do not alternate".into());
            }
            self.in_integer_block = open;
            return Ok(());
        }
        let entries = pairs(tokens, 1)?;
        let name = tokens[0];
        if self.cols.last().is_none_or(|col| col.name != name) {
            if self.col_index.contains_key(name) {
                return Err(format!("column {name} is not contiguous"));
            }
            self.col_index.insert(name.to_string(), self.cols.len());
            let integer = self.in_integer_block;
            self.cols.push(ColDraft { name: name.to_string(), integer, cost: None, lower: None, upper: None });
        }
        let index = self.cols.len() - 1;
        for (row, value) in entries {
            if self.objective.as_deref() == Some(row) {
                set_once(&mut self.cols[index].cost, value, "an objective coefficient")?;
                continue;
            }
            let row = self.row_index.get(row).ok_or_else(|| format!("unknown row {row}"))?;
            let coefs = &mut self.rows[*row].coefs;
            if value.is_zero() || coefs.last().is_some_and(|(col, _)| *col == index) {
                return Err("a matrix coefficient is zero or given twice".into());
            }
            coefs.push((index, value));
        }
        Ok(())
    }

    fn rhs(&mut self, tokens: &[&str]) -> Result<(), String> {
        for (row, value) in pairs(tokens, 1)? {
            if self.objective.as_deref() == Some(row) {
                // The right-hand side of the objective row is the negated objective constant.
                set_once(&mut self.offset, -value, "the objective constant")?;
                continue;
            }
            let row = self.row_index.get(row).ok_or_else(|| format!("unknown row {row}"))?;
            set_once(&mut self.rows[*row].rhs, value, "a right-hand side")?;
        }
        Ok(())
    }

    fn range(&mut self, tokens: &[&str]) -> Result<(), String> {
        for (row, value) in pairs(tokens, 1)? {
            let row = self.row_index.get(row).ok_or_else(|| format!("unknown row {row}"))?;
            set_once(&mut self.rows[*row].range, value, "a range")?;
        }
        Ok(())
    }

    fn bound(&mut self, tokens: &[&str]) -> Result<(), String> {
        if tokens.len() < 3 || tokens.len() > 4 {
            return Err("expected a bound type, a set name, a column and at most one value".into());
        }
        let index = *self.col_index.get(tokens[2]).ok_or_else(|| format!("unknown column {}", tokens[2]))?;
        let col = &mut self.cols[index];
        let value = || match tokens.get(3) {
            Some(text) => number(text).map(Ext::Finite),
            None => Err("this bound type needs a value".to_string()),
        };
        let (lower, upper) = match tokens[0] {
            "LO" => (Some(value()?), None),
            "UP" => (None, Some(value()?)),
            "FX" => (Some(value()?), Some(value()?)),
            "FR" => (Some(Ext::NegInf), Some(Ext::PosInf)),
            "MI" => (Some(Ext::NegInf), None),
            "PL" => (None, Some(Ext::PosInf)),
            "BV" => {
                col.integer = true;
                (Some(Ext::Finite(Q::zero())), Some(Ext::Finite(Q::from_integer(1.into()))))
            }
            other => return Err(format!("unsupported bound type {other:?}")),
        };
        if let Some(lower) = lower {
            set_once(&mut col.lower, lower, "a lower bound")?;
        }
        if let Some(upper) = upper {
            set_once(&mut col.upper, upper, "an upper bound")?;
        }
        Ok(())
    }

    fn finish(self) -> Result<Instance, String> {
        if self.section != Section::End {
            return Err("missing ENDATA".into());
        }
        let mut rows = Vec::with_capacity(self.rows.len());
        for row in self.rows {
            let rhs = row.rhs.unwrap_or_else(Q::zero);
            let (lower, upper) = match (row.kind, row.range) {
                ('L', None) => (Ext::NegInf, Ext::Finite(rhs)),
                ('G', None) => (Ext::Finite(rhs), Ext::PosInf),
                ('L', Some(range)) => (Ext::Finite(&rhs - range.abs()), Ext::Finite(rhs)),
                ('G', Some(range)) => (Ext::Finite(rhs.clone()), Ext::Finite(rhs + range.abs())),
                (_, Some(range)) if range.is_negative() => (Ext::Finite(&rhs + range), Ext::Finite(rhs)),
                (_, Some(range)) => (Ext::Finite(rhs.clone()), Ext::Finite(rhs + range)),
                (_, None) => (Ext::Finite(rhs.clone()), Ext::Finite(rhs)),
            };
            rows.push(Row { name: row.name, lower, upper, coefs: row.coefs });
        }
        let mut cols = Vec::with_capacity(self.cols.len());
        for col in self.cols {
            // Readers disagree on the default bounds of an integer column and on the
            // lower bound implied by a negative upper bound, so both must be explicit.
            let negative_upper = matches!(&col.upper, Some(Ext::Finite(upper)) if upper.is_negative());
            let ambiguous = if col.integer { col.lower.is_none() || col.upper.is_none() } else { negative_upper };
            if ambiguous && (col.lower.is_none() || col.upper.is_none()) {
                return Err(format!("column {} has bounds whose meaning depends on the MPS dialect", col.name));
            }
            cols.push(Col {
                name: col.name,
                lower: col.lower.unwrap_or_else(|| Ext::Finite(Q::zero())),
                upper: col.upper.unwrap_or(Ext::PosInf),
                integer: col.integer,
                cost: col.cost.unwrap_or_else(Q::zero),
            });
        }
        let instance = Instance {
            name: self.name.ok_or("missing NAME")?,
            objective_name: self.objective.ok_or("missing objective row")?,
            sense: self.sense.unwrap_or(Sense::Min),
            offset: self.offset.unwrap_or_else(Q::zero),
            cols,
            rows,
        };
        instance.validate()?;
        Ok(instance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::{q, ratio};

    /// HiGHS 1.16.0 reports objective 21.25 at (10, -12.5) for this text, which fixes
    /// the reading of OBJSENSE and of the objective row's right-hand side.
    const GOLDEN: &str = "\
NAME t
OBJSENSE
    MAX
ROWS
 N cost
 L r1
 G r2
 E r3
 L r4
COLUMNS
 MARKER 'MARKER' 'INTORG'
 xa cost 3
 xa r1 2
 xa r2 1
 MARKER 'MARKER' 'INTEND'
 yb cost 1.5
 yb r1 1
 yb r4 -1
 zc r3 4
RHS
 RHS cost -10
 RHS r1 7.5
 RHS r2 1
 RHS r3 2
 RHS r4 13
RANGES
 RNG r4 3
BOUNDS
 LO BND xa 0
 UP BND xa 10
 MI BND yb
 UP BND yb 2.25
 FR BND zc
ENDATA
";

    #[test]
    fn golden_text_means_what_highs_reads() {
        let instance = parse(GOLDEN).unwrap();
        assert_eq!(instance.sense, Sense::Max);
        assert_eq!(instance.offset, q(10));
        assert_eq!(instance.objective(&[q(10), ratio(-25, 2), ratio(1, 2)]), ratio(85, 4));
        let yb = &instance.cols[1];
        assert_eq!((&yb.lower, &yb.upper, yb.integer), (&Ext::NegInf, &Ext::Finite(ratio(9, 4)), false));
        assert!(instance.cols[0].integer && !instance.cols[2].integer);
        assert_eq!(instance.cols[2].lower, Ext::NegInf);
        let bounds = |row: usize| (instance.rows[row].lower.clone(), instance.rows[row].upper.clone());
        assert_eq!(bounds(0), (Ext::NegInf, Ext::Finite(ratio(15, 2))));
        assert_eq!(bounds(1), (Ext::Finite(q(1)), Ext::PosInf));
        assert_eq!(bounds(2), (Ext::Finite(q(2)), Ext::Finite(q(2))));
        assert_eq!(bounds(3), (Ext::Finite(q(10)), Ext::Finite(q(13))));
        assert_eq!(instance.rows[0].coefs, vec![(0, q(2)), (1, q(1))]);
    }

    #[test]
    fn writing_then_reading_is_the_identity() {
        let instance = parse(GOLDEN).unwrap();
        assert_eq!(write(&instance).unwrap(), GOLDEN);
        assert_eq!(parse(&write(&instance).unwrap()).unwrap(), instance);
    }

    #[test]
    fn dialect_dependent_files_are_refused() {
        let with = |from: &str, to: &str| {
            assert!(GOLDEN.contains(from), "{from:?}");
            parse(&GOLDEN.replace(from, to))
        };
        // An integer column without both bounds: readers disagree on the default upper bound.
        assert!(with(" UP BND xa 10\n", "").is_err());
        // A negative upper bound without a lower bound: readers disagree on the lower bound.
        assert!(with(" MI BND yb\n UP BND yb 2.25\n", " UP BND yb -1\n").is_err());
        assert!(with(" MI BND yb\n UP BND yb 2.25\n", " UP BND yb 1\n").is_ok());
        assert!(with(" RHS r1 7.5\n", " RHS r1 7.5\n RHS r1 8\n").is_err());
        assert!(with(" xa r1 2\n", " xa r1 2\n xa r1 2\n").is_err());
        assert!(with(" RHS r2 1\n", " RHS r2 one\n").is_err());
        assert!(with(" N cost\n", " N cost\n N free\n").is_err());
        assert!(with(" FR BND zc\n", " SC BND zc 4\n").is_err());
        assert!(with("ENDATA\n", "").is_err());
        assert!(with(" zc r3 4\n", " zc r3 4\n xa r3 1\n").is_err());
    }

    #[test]
    fn unwritable_instances_are_refused() {
        let mut instance = parse(GOLDEN).unwrap();
        instance.cols[0].cost = ratio(1, 3);
        assert!(write(&instance).is_err());
        let mut instance = parse(GOLDEN).unwrap();
        instance.cols[1].name = "RHS".into();
        assert!(write(&instance).is_err());
        let mut instance = parse(GOLDEN).unwrap();
        instance.rows[0].coefs.reverse();
        assert!(write(&instance).is_err());
    }

    /// Ranges as every reader takes them, and as HiGHS 1.16.0 solves them: on an L row
    /// the range reaches down from the right-hand side and on a G row up, whatever its
    /// sign; on an E row it reaches up if positive and down if negative.
    #[test]
    fn ranges_reach_the_way_the_row_type_and_their_sign_say() {
        let text = "NAME r\nROWS\n N obj\n G g1\n G g2\n E e1\n E e2\n L l1\n L l2\nCOLUMNS\n x obj 1\n x g1 1\n x g2 1\n x e1 1\n \
                    x e2 1\n x l1 1\n x l2 1\nRHS\n RHS g1 10\n RHS g2 10\n RHS e1 10\n RHS e2 10\n RHS l1 10\n RHS l2 10\nRANGES\n \
                    RNG g1 4\n RNG g2 -4\n RNG e1 4\n RNG e2 -4\n RNG l1 4\n RNG l2 -4\nBOUNDS\n LO BND x 0\n UP BND x 100\nENDATA\n";
        let instance = parse(text).unwrap();
        let sides: Vec<(Ext, Ext)> = instance.rows.iter().map(|row| (row.lower.clone(), row.upper.clone())).collect();
        let between = |lower: i64, upper: i64| (Ext::Finite(q(lower)), Ext::Finite(q(upper)));
        assert_eq!(sides, [between(10, 14), between(10, 14), between(10, 14), between(6, 10), between(6, 10), between(6, 10)]);
        assert_eq!(parse(&write(&instance).unwrap()).unwrap(), instance);
    }

    #[test]
    fn layout_is_read_as_the_format_says_and_no_more_loosely() {
        let with = |from: &str, to: &str| {
            assert!(GOLDEN.contains(from), "{from:?}");
            parse(&GOLDEN.replace(from, to))
        };
        let golden = parse(GOLDEN).unwrap();
        // Two pairs on a line, comments and blank lines change nothing.
        assert_eq!(with(" xa r1 2\n xa r2 1\n", " xa r1 2 r2 1\n").unwrap(), golden);
        assert_eq!(with(" RHS r1 7.5\n RHS r2 1\n", " RHS r1 7.5 r2 1\n").unwrap(), golden);
        assert_eq!(with("ROWS\n", "* a comment\n\n   \nROWS\n").unwrap(), golden);
        assert_eq!(with("OBJSENSE\n    MAX\n", "OBJSENSE MAX\n").unwrap(), golden);
        // Three pairs, no pair, or half a pair.
        assert!(with(" RHS r1 7.5\n RHS r2 1\n RHS r3 2\n", " RHS r1 7.5 r2 1 r3 2\n").is_err());
        assert!(with(" zc r3 4\n", " zc\n").is_err());
        assert!(with(" zc r3 4\n", " zc r3\n").is_err());
        // Text where none belongs.
        assert!(with("    MAX\n", "    MAX extra\n").is_err());
        assert!(with("OBJSENSE\n    MAX\n", "OBJSENSE MAX extra\n").is_err());
        assert!(with("NAME t\n", "NAME\n").is_err());
        assert!(with("ROWS\n", "ROWS extra\n").is_err());
        assert!(with(" UP BND xa 10\n", " UP BND\n").is_err());
        assert!(with(" UP BND xa 10\n", " UP BND xa 10 11\n").is_err());
        // A row declared twice, a row named like the objective, a zero coefficient.
        assert!(with(" L r1\n", " L r1\n L r1\n").is_err());
        assert!(with(" L r4\n", " L r4\n L cost\n").is_err());
        assert!(with(" zc r3 4\n", " zc r3 0\n").is_err());
    }

    #[test]
    fn a_fixed_column_is_written_as_fixed() {
        let mut instance = parse(GOLDEN).unwrap();
        instance.cols[0].lower = Ext::Finite(q(10));
        let text = write(&instance).unwrap();
        assert!(text.contains(" FX BND xa 10\n") && !text.contains(" UP BND xa"), "{text}");
        assert_eq!(parse(&text).unwrap(), instance);
    }
}
