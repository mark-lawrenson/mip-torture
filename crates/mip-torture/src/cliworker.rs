//! Workers for solvers that only have a command line: each request runs the solver
//! once and translates its output files into a protocol reply. These run inside the
//! sandbox, next to the solver they wrap.

use crate::protocol::{field, Fields, Reply, Request};
use mt_kernel::mps;
use mt_kernel::num::parse_rational;
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, Write};
use std::os::unix::process::ExitStatusExt;
use std::process::Command;

pub fn run(kind: &str, binary: &str) -> io::Result<()> {
    let solve: fn(&str, &Request) -> Result<Fields, String> = match kind {
        "highs-cli" => highs,
        "scip" => |binary, request| scip(binary, request, false),
        "scip-exact" => |binary, request| scip(binary, request, true),
        other => return Err(io::Error::other(format!("unknown worker kind {other:?}"))),
    };
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        let reply = match Request::parse(&line) {
            Some(request) => {
                let fields = solve(binary, &request).unwrap_or_else(|reason| failure("error", "reason", &reason));
                Reply { id: request.id, fields }
            }
            None => Reply { id: "?".into(), fields: failure("error", "reason", "bad request") },
        };
        writeln!(out, "{}", reply.encode())?;
        out.flush()?;
    }
    Ok(())
}

fn failure(status: &str, key: &str, value: &str) -> Fields {
    vec![field("status", status), field(key, value.replace(char::is_whitespace, "-"))]
}

/// The column names of the model, in file order.
fn columns(path: &str) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    Ok(mps::parse(&text)?.cols.into_iter().map(|col| col.name).collect())
}

/// Runs the solver; a death by signal or an exit code outside `accepted` is the reply.
/// What the solver printed, and what it printed as errors.
fn execute(command: &mut Command, accepted: &[i32]) -> Result<Result<(String, String), Fields>, String> {
    let output = command.output().map_err(|error| format!("cannot run the solver: {error}"))?;
    if let Some(signal) = output.status.signal() {
        return Ok(Err(failure("crashed", "signal", &signal.to_string())));
    }
    let code = output.status.code().unwrap_or(-1);
    if !accepted.contains(&code) {
        return Ok(Err(failure("crashed", "code", &code.to_string())));
    }
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    Ok(Ok((text(&output.stdout), text(&output.stderr))))
}

/// The point as protocol text: one accepted number per column, in column order.
fn point(names: &[String], values: &HashMap<&str, &str>, default: Option<&str>, ok: fn(&str) -> bool) -> Result<String, String> {
    let value = |name: &String| match values.get(name.as_str()).copied().or(default) {
        Some(text) if ok(text) => Ok(text),
        other => Err(format!("no usable value for column {name}: {other:?}")),
    };
    Ok(names.iter().map(value).collect::<Result<Vec<_>, _>>()?.join(","))
}

fn is_float(text: &str) -> bool {
    text.parse::<f64>().is_ok()
}

fn highs(binary: &str, request: &Request) -> Result<Fields, String> {
    let names = columns(&request.path)?;
    let mut options = String::from("write_solution_style = 0\nlog_to_console = false\n");
    for (key, value) in &request.options {
        let key = match key.as_str() {
            "seed" => "random_seed",
            "rel_gap" => "mip_rel_gap",
            "abs_gap" => "mip_abs_gap",
            other => other,
        };
        options.push_str(&format!("{key} = {value}\n"));
    }
    fs::write("highs.opt", options).map_err(|error| error.to_string())?;
    let _ = fs::remove_file("highs.sol");
    let mut command = Command::new(binary);
    command.args(["--options_file", "highs.opt", "--solution_file", "highs.sol", &request.path]);
    // The exit code is a HighsStatus: 1 is a warning, such as 1.12 to 1.15 give when
    // they write the solution of a model without rows. The answer is judged as any other.
    let outcome = execute(&mut command, &[0, 1])?;
    // Releases before 1.15 append to a log file whatever the options say.
    let _ = fs::remove_file("HiGHS.log");
    if let Err(reply) = outcome {
        return Ok(reply);
    }
    let text = fs::read_to_string("highs.sol").map_err(|_| "the solver wrote no solution file".to_string())?;
    let lines: Vec<&str> = text.lines().collect();
    let after = |header: &str| lines.iter().position(|line| line.starts_with(header)).and_then(|at| lines.get(at + 1)).copied();
    let model_status = after("Model status").ok_or("no model status")?.to_ascii_lowercase();
    let status = match model_status.as_str() {
        "optimal" => "optimal",
        "infeasible" => "infeasible",
        "unbounded" => "unbounded",
        text if text.contains("infeasible or unbounded") => "infeasible_or_unbounded",
        text if ["limit", "interrupt", "unknown", "objective"].iter().any(|word| text.contains(word)) => "limit",
        text => return Ok(failure("error", "reason", text)),
    };
    let mut fields = vec![field("status", status)];
    let has_point = after("# Primal solution values") == Some("Feasible") && matches!(status, "optimal" | "limit");
    let labelled =
        |label: &str| lines.iter().find_map(|line| line.strip_prefix(label)).map(str::trim).filter(|text| is_float(text));
    let objective = labelled("Objective ").filter(|_| has_point);
    if let Some(objective) = objective {
        fields.push(field("objective", objective));
    }
    // An LP has no bound line: solved to optimality, its objective is its bound.
    if let Some(bound) = labelled("Objective_bound ").or(objective.filter(|_| status == "optimal")) {
        fields.push(field("dual_bound", bound));
    }
    if has_point {
        let start = lines.iter().position(|line| line.starts_with("# Columns")).ok_or("no columns in the solution file")?;
        let values: HashMap<&str, &str> =
            lines[start + 1..].iter().take(names.len()).filter_map(|line| line.split_once(' ')).collect();
        fields.push(field("x", point(&names, &values, None, is_float)?));
    }
    Ok(fields)
}

fn scip(binary: &str, request: &Request, exact: bool) -> Result<Fields, String> {
    let names = columns(&request.path)?;
    let mut commands = Vec::new();
    if exact {
        commands.push("set exact enable TRUE".to_string());
        // SCIP 10.1.0 can loop forever in exact separation, ignoring its time limit
        // (bank/reference/scip-exact-separation-hang.mps). The reference needs no cuts.
        commands.push("set separating emphasis off".to_string());
        // By default SCIP bounds most nodes by shifting floating-point duals. That called feasible
        // models infeasible and gave optima that were too high, without an error
        // (bank/reference/scip-exact-false-infeasible.mps). An exact LP at each node does not.
        commands.push("set exact safedbmethod e".to_string());
    }
    for (key, value) in &request.options {
        commands.push(match key.as_str() {
            "time_limit" => format!("set limits time {value}"),
            "seed" => format!("set randomization randomseedshift {value}"),
            "rel_gap" => format!("set limits gap {value}"),
            "abs_gap" => format!("set limits absgap {value}"),
            // This build of SCIP is sequential.
            "threads" => continue,
            other => format!("set {} {value}", other.replace('/', " ")),
        });
    }
    let _ = fs::remove_file("scip.sol");
    commands.extend([format!("read {}", request.path), "optimize".into(), "write solution scip.sol".into(), "quit".into()]);
    let mut command = Command::new(binary);
    for line in &commands {
        command.args(["-c", line]);
    }
    let (log, errors) = match execute(&mut command, &[0])? {
        Ok(printed) => printed,
        Err(reply) => return Ok(reply),
    };
    // SCIP 10.1.0 exact can print "ERROR: cannot branch on all-fixed LP", drop the node, and go on
    // to "optimal solution found" at a value that is not (bank/reference-wrong-dcc61c92). A
    // reference that says it erred has no answer.
    if let Some(line) = errors.lines().chain(log.lines()).find(|line| exact && line.contains("ERROR")) {
        return Ok(failure("error", "reason", line));
    }
    let labelled = |label: &str| {
        let line = log.lines().rev().find(|line| line.starts_with(label))?;
        line.split_once(':').map(|(_, rest)| rest.trim())
    };
    let status_line = labelled("SCIP Status").ok_or("no status in the solver log")?;
    let status = match status_line.rsplit_once('[').map_or(status_line, |(_, text)| text.trim_end_matches(']')) {
        "optimal solution found" => "optimal",
        "infeasible" => "infeasible",
        "unbounded" => "unbounded",
        "infeasible or unbounded" => "infeasible_or_unbounded",
        text if text.contains("limit") || text.contains("interrupt") || text.contains("gap") => "limit",
        text => return Ok(failure("error", "reason", text)),
    };
    let mut fields = vec![field("status", status)];
    let solution = fs::read_to_string("scip.sol").unwrap_or_default();
    let mut values = HashMap::new();
    let mut objective = None;
    for line in solution.lines() {
        let mut tokens = line.split_whitespace();
        match (tokens.next(), tokens.next()) {
            (Some("objective"), Some("value:")) => objective = tokens.next(),
            (Some("solution"), Some("status:")) | (Some("no"), Some("solution")) => {}
            (Some(name), Some(value)) => {
                values.insert(name, value);
            }
            _ => {}
        }
    }
    let ok: fn(&str) -> bool = if exact { |text| parse_rational(text).is_some() } else { is_float };
    let has_point = objective.is_some_and(ok) && matches!(status, "optimal" | "limit");
    if has_point {
        fields.push(field("objective", objective.unwrap_or_default()));
    }
    let bound = labelled(if exact { "Exact Dual Bound" } else { "Dual Bound" }).and_then(|text| text.split_whitespace().next());
    // SCIP prints an infinite bound as 1e+20 in floating point and as a word in exact mode.
    let bound = bound.map(|text| match (text.parse::<f64>(), text.trim_start_matches(['+', '-']).starts_with("inf")) {
        (Ok(value), _) if value.abs() >= 1e20 => {
            if value > 0.0 {
                "inf"
            } else {
                "-inf"
            }
        }
        (_, true) => {
            if text.starts_with('-') {
                "-inf"
            } else {
                "inf"
            }
        }
        _ => text,
    });
    if let Some(bound) = bound.filter(|text| ok(text) || text.ends_with("inf")).filter(|_| matches!(status, "optimal" | "limit"))
    {
        fields.push(field("dual_bound", bound));
    }
    if has_point {
        // SCIP leaves variables at zero out of its solution file.
        fields.push(field("x", point(&names, &values, Some("0"), ok)?));
    }
    Ok(fields)
}
