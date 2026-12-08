//! A mixed-integer linear program with exact rational data.

use crate::num::{Ext, Q};
use num_traits::Zero;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    Min,
    Max,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Col {
    pub name: String,
    pub lower: Ext,
    pub upper: Ext,
    pub integer: bool,
    pub cost: Q,
}

/// `lower <= sum(coef * x[col]) <= upper`, with `coefs` sorted by column and free of zeros.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub lower: Ext,
    pub upper: Ext,
    pub coefs: Vec<(usize, Q)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    pub name: String,
    pub objective_name: String,
    pub sense: Sense,
    pub offset: Q,
    pub cols: Vec<Col>,
    pub rows: Vec<Row>,
}

/// Words a name must not be, because some MPS reader could take them for structure.
const RESERVED: [&str; 37] = [
    "NAME",
    "OBJSENSE",
    "OBJSENSEMAX",
    "ROWS",
    "COLUMNS",
    "RHS",
    "RANGES",
    "BOUNDS",
    "ENDATA",
    "MARKER",
    "MAX",
    "MIN",
    "MAXIMIZE",
    "MINIMIZE",
    "RNG",
    "BND",
    "SOS",
    "QUADOBJ",
    "QMATRIX",
    "QCMATRIX",
    "INDICATORS",
    "LAZYCONS",
    "USERCUTS",
    "N",
    "L",
    "G",
    "E",
    "LO",
    "UP",
    "FX",
    "FR",
    "MI",
    "PL",
    "BV",
    "LI",
    "UI",
    "SC",
];

/// Whether every MPS reader will take `name` for a name: a short identifier that is
/// neither a keyword nor something `strtod` accepts as a number.
pub fn valid_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && name.len() <= 32
        && !RESERVED.contains(&upper.as_str())
        && !upper.starts_with("INF")
        && !upper.starts_with("NAN")
}

impl Instance {
    /// Checks the structural rules every other function in the kernel relies on.
    pub fn validate(&self) -> Result<(), String> {
        if self.cols.is_empty() {
            return Err("an instance needs at least one column".into());
        }
        let mut row_names = HashSet::from([self.objective_name.as_str()]);
        let mut col_names = HashSet::new();
        for name in [&self.name, &self.objective_name] {
            if !valid_name(name) {
                return Err(format!("invalid name {name:?}"));
            }
        }
        for col in &self.cols {
            if !valid_name(&col.name) || !col_names.insert(col.name.as_str()) {
                return Err(format!("invalid or repeated column name {:?}", col.name));
            }
            if col.lower == Ext::PosInf || col.upper == Ext::NegInf || col.lower > col.upper {
                return Err(format!("column {} has empty bounds", col.name));
            }
        }
        for row in &self.rows {
            if !valid_name(&row.name) || !row_names.insert(row.name.as_str()) {
                return Err(format!("invalid or repeated row name {:?}", row.name));
            }
            if row.lower == Ext::PosInf || row.upper == Ext::NegInf || row.lower > row.upper {
                return Err(format!("row {} has empty bounds", row.name));
            }
            if row.lower == Ext::NegInf && row.upper == Ext::PosInf {
                return Err(format!("row {} is free", row.name));
            }
            let mut next = 0;
            for (col, coef) in &row.coefs {
                if *col < next || *col >= self.cols.len() || coef.is_zero() {
                    return Err(format!("row {} has unsorted, repeated, out-of-range or zero coefficients", row.name));
                }
                next = col + 1;
            }
        }
        Ok(())
    }

    pub fn activity(&self, row: &Row, x: &[Q]) -> Q {
        row.coefs.iter().map(|(col, coef)| coef * &x[*col]).sum()
    }

    /// The objective value of `x` as the instance states it, offset included.
    pub fn objective(&self, x: &[Q]) -> Q {
        self.cols.iter().zip(x).map(|(col, value)| &col.cost * value).sum::<Q>() + &self.offset
    }

    /// Maps an objective value to the scale on which smaller is better, and back.
    pub fn min_form(&self, value: &Q) -> Q {
        match self.sense {
            Sense::Min => value.clone(),
            Sense::Max => -value,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::q;

    #[test]
    fn names_are_identifiers_that_no_reader_takes_for_anything_else() {
        for good in ["x1", "_a", "a_b", "Zz9", "abcdefghijklmnopqrstuvwxyz012345"] {
            assert!(valid_name(good), "{good:?}");
        }
        let long = "abcdefghijklmnopqrstuvwxyz0123456";
        for bad in ["", "1x", "-a", "a-b", "a.b", "a b", long, "rhs", "RHS", "Bnd", "inf", "Infinity", "nan1", "é"] {
            assert!(!valid_name(bad), "{bad:?}");
        }
    }

    /// min x + y  s.t.  1 <= x + y <= 2,  x - y >= 0,  x in [0, 4],  y free.
    fn valid() -> Instance {
        let fin = |value: i64| Ext::Finite(q(value));
        Instance {
            name: "m".into(),
            objective_name: "obj".into(),
            sense: Sense::Min,
            offset: q(0),
            cols: vec![
                Col { name: "x".into(), lower: fin(0), upper: fin(4), integer: false, cost: q(1) },
                Col { name: "y".into(), lower: Ext::NegInf, upper: Ext::PosInf, integer: false, cost: q(1) },
            ],
            rows: vec![
                Row { name: "r1".into(), lower: fin(1), upper: fin(2), coefs: vec![(0, q(1)), (1, q(1))] },
                Row { name: "r2".into(), lower: fin(0), upper: Ext::PosInf, coefs: vec![(0, q(1)), (1, q(-1))] },
            ],
        }
    }

    #[test]
    fn validation_refuses_each_broken_rule_and_nothing_else() {
        let fin = |value: i64| Ext::Finite(q(value));
        let with = |change: &dyn Fn(&mut Instance)| {
            let mut instance = valid();
            change(&mut instance);
            instance.validate()
        };
        assert_eq!(valid().validate(), Ok(()));
        // What is allowed: fixed columns, equality rows, rows bounded on one side only, rows without columns.
        assert_eq!(with(&|instance| instance.cols[0].lower = fin(4)), Ok(()));
        assert_eq!(with(&|instance| instance.rows[0].lower = fin(2)), Ok(()));
        assert_eq!(with(&|instance| instance.rows[0].lower = Ext::NegInf), Ok(()));
        assert_eq!(with(&|instance| instance.rows[0].coefs.clear()), Ok(()));
        assert_eq!(with(&|instance| drop(instance.rows[0].coefs.remove(0))), Ok(()));
        // What is not.
        let refused: [&dyn Fn(&mut Instance); 19] = [
            &|instance| instance.cols.clear(),
            &|instance| instance.name = "1m".into(),
            &|instance| instance.objective_name = "a b".into(),
            &|instance| instance.cols[1].name = "x".into(),
            &|instance| instance.cols[1].name = "2y".into(),
            &|instance| instance.cols[0].lower = fin(5),
            &|instance| instance.cols[1].lower = Ext::PosInf,
            &|instance| instance.cols[1].upper = Ext::NegInf,
            &|instance| instance.rows[1].name = "r1".into(),
            &|instance| instance.rows[1].name = "obj".into(),
            &|instance| instance.rows[1].name = "r 2".into(),
            &|instance| instance.rows[0].lower = fin(3),
            &|instance| (instance.rows[0].lower, instance.rows[0].upper) = (Ext::PosInf, Ext::PosInf),
            &|instance| (instance.rows[0].lower, instance.rows[0].upper) = (Ext::NegInf, Ext::NegInf),
            &|instance| instance.rows[1].lower = Ext::NegInf,
            &|instance| instance.rows[0].coefs.reverse(),
            &|instance| instance.rows[0].coefs[1].0 = 0,
            &|instance| instance.rows[0].coefs[1].0 = 2,
            &|instance| instance.rows[0].coefs[1].1 = q(0),
        ];
        for (index, change) in refused.iter().enumerate() {
            assert!(with(change).is_err(), "broken rule {index} was accepted");
        }
    }
}
