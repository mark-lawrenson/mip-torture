//! The worker protocol: one request line in, one reply line out.
//!
//! ```text
//! -> solve <id> <mps-path> [key=value ...]
//! <- done <id> status=<status> [key=value ...]
//! ```
//!
//! Request keys are `time_limit` (seconds), `threads`, `seed`, `rel_gap`, `abs_gap`,
//! or a solver's own option name. Reply statuses are `optimal`, `infeasible`,
//! `unbounded`, `infeasible_or_unbounded`, `limit`, `error` and `crashed`; reply keys
//! are `objective`, `dual_bound`, `x` (comma-separated, one value per column in file
//! order), optional `nodes`, `lp_iterations`, `ipm_iterations` and
//! `crossover_iterations` for benchmark diagnostics, the `discarded_*` counts of
//! `engine::DISCARDED`, `serial_work` (counted work of the main thread, which `work`
//! wants repeated), `solved_again` (1 if a MIP was solved again without presolve), and
//! `reason`, `signal` or `code` for failures. Numbers are decimal text; the
//! exact reference solver replies with rationals `n/d`.
//!
//! A reply is unchecked input: these parsers accept only what they understand.

use mt_kernel::num::{parse_rational, Ext, Q};
use mt_kernel::rules::{Claim, Status};

pub type Fields = Vec<(String, String)>;

fn fields(tokens: std::str::SplitWhitespace<'_>) -> Fields {
    tokens.filter_map(|token| token.split_once('=')).map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

fn encode(verb: &str, head: &[&str], fields: &Fields) -> String {
    let mut line = format!("{verb} {}", head.join(" "));
    for (key, value) in fields {
        line.push_str(&format!(" {key}={value}"));
    }
    line
}

pub fn get<'a>(fields: &'a Fields, key: &str) -> Option<&'a str> {
    fields.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str())
}

pub fn field(key: &str, value: impl ToString) -> (String, String) {
    (key.to_string(), value.to_string())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub id: String,
    pub path: String,
    pub options: Fields,
}

impl Request {
    pub fn encode(&self) -> String {
        encode("solve", &[&self.id, &self.path], &self.options)
    }

    pub fn parse(line: &str) -> Option<Request> {
        let mut tokens = line.split_whitespace();
        (tokens.next()? == "solve").then_some(())?;
        Some(Request { id: tokens.next()?.to_string(), path: tokens.next()?.to_string(), options: fields(tokens) })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub id: String,
    pub fields: Fields,
}

impl Reply {
    pub fn encode(&self) -> String {
        encode("done", &[&self.id], &self.fields)
    }

    pub fn parse(line: &str) -> Option<Reply> {
        let mut tokens = line.split_whitespace();
        (tokens.next()? == "done").then_some(())?;
        Some(Reply { id: tokens.next()?.to_string(), fields: fields(tokens) })
    }
}

fn status(fields: &Fields) -> Result<Status, String> {
    match get(fields, "status") {
        Some("optimal") => Ok(Status::Optimal),
        Some("infeasible") => Ok(Status::Infeasible),
        Some("unbounded") => Ok(Status::Unbounded),
        Some("infeasible_or_unbounded") => Ok(Status::InfeasibleOrUnbounded),
        Some("limit") => Ok(Status::Limit),
        Some("error") => Ok(Status::Error),
        other => Err(format!("unknown status {other:?}")),
    }
}

fn list<T>(fields: &Fields, parse: impl Fn(&str) -> Option<T>) -> Result<Option<Vec<T>>, String> {
    let Some(text) = get(fields, "x") else {
        return Ok(None);
    };
    text.split(',')
        .map(|value| parse(value).ok_or_else(|| format!("bad value {value:?} in x")))
        .collect::<Result<_, _>>()
        .map(Some)
}

/// A floating-point solver's reply as a claim. Non-finite values are kept: the kernel judges them.
pub fn claim(fields: &Fields) -> Result<Claim, String> {
    let number = |key: &str| match get(fields, key) {
        Some(text) => text.parse::<f64>().map(Some).map_err(|_| format!("bad value {text:?} for {key}")),
        None => Ok(None),
    };
    Ok(Claim {
        status: status(fields)?,
        point: list(fields, |value| value.parse::<f64>().ok())?,
        objective: number("objective")?,
        dual_bound: number("dual_bound")?,
    })
}

/// The exact reference solver's reply.
pub struct ExactClaim {
    pub status: Status,
    pub point: Option<Vec<Q>>,
    pub dual_bound: Option<Ext>,
}

pub fn exact_claim(fields: &Fields) -> Result<ExactClaim, String> {
    let dual_bound = match get(fields, "dual_bound") {
        None => None,
        Some("inf") => Some(Ext::PosInf),
        Some("-inf") => Some(Ext::NegInf),
        Some(text) => Some(Ext::Finite(parse_rational(text).ok_or_else(|| format!("bad dual bound {text:?}"))?)),
    };
    Ok(ExactClaim { status: status(fields)?, point: list(fields, parse_rational)?, dual_bound })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_round_trip() {
        let request =
            Request { id: "7".into(), path: "case.mps".into(), options: vec![field("threads", 2), field("rel_gap", 0)] };
        assert_eq!(request.encode(), "solve 7 case.mps threads=2 rel_gap=0");
        assert_eq!(Request::parse(&request.encode()), Some(request));
        let reply = Reply::parse("done 7 status=optimal objective=1.5 dual_bound=-inf x=1,0.5").unwrap();
        assert_eq!(Reply::parse(&reply.encode()), Some(reply.clone()));
        let claim = claim(&reply.fields).unwrap();
        assert_eq!((claim.status, claim.point, claim.objective), (Status::Optimal, Some(vec![1.0, 0.5]), Some(1.5)));
        assert_eq!(claim.dual_bound, Some(f64::NEG_INFINITY));
        assert_eq!(Request::parse("done 7 x"), None);
        assert_eq!(Reply::parse("solve 7 x"), None);
    }

    #[test]
    fn replies_that_are_not_understood_are_refused() {
        let parse = |line: &str| claim(&Reply::parse(line).unwrap().fields);
        assert!(parse("done 1 status=fine").is_err());
        assert!(parse("done 1 objective=1").is_err());
        assert!(parse("done 1 status=optimal x=1,,2").is_err());
        assert!(parse("done 1 status=optimal x=1,two").is_err());
        assert!(parse("done 1 status=optimal objective=1.5.2").is_err());
        let exact = exact_claim(&Reply::parse("done 1 status=optimal dual_bound=85/4 x=10,-25/2").unwrap().fields).unwrap();
        assert_eq!(
            exact.point.map(|x| x.iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            Some(vec!["10".into(), "-25/2".into()])
        );
        assert!(exact_claim(&Reply::parse("done 1 status=optimal x=1/0").unwrap().fields).is_err());
    }
}
