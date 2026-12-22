//! The verdict rules.
//!
//! Every statement about an instance is a bound on one number: its optimum `z*` in
//! min-form (`+inf` if infeasible, `-inf` if unbounded). `Facts` holds the bounds
//! that are proven. `assess` audits one solver's claim against the instance it was
//! given and extracts the bounds it asserts. `confront` convicts a claim that
//! contradicts a fact, and `compare` reports two claims that contradict each other.

use crate::audit::{audit, exact_point, Audit, Tier};
use crate::model::{Instance, Sense};
use crate::num::{approx, from_f64, q, Ext, Q};
use crate::tol;
use num_traits::{Signed, Zero};

/// The kinds of finding the kernel can emit.
pub mod kind {
    pub const INFEASIBLE_POINT: &str = "wrong.infeasible-point";
    pub const OBJECTIVE: &str = "wrong.objective";
    pub const FALSE_INFEASIBLE: &str = "wrong.false-infeasible";
    pub const FALSE_OPTIMAL: &str = "wrong.false-optimal";
    pub const DUAL_BOUND: &str = "wrong.dual-bound";
    pub const FALSE_UNBOUNDED: &str = "wrong.false-unbounded";
    pub const FALSE_INFEASIBLE_OR_UNBOUNDED: &str = "wrong.false-infeasible-or-unbounded";
    pub const SELF_INCONSISTENT: &str = "wrong.self-inconsistent";
    pub const VIOLATION: &str = "numerical.violation";
    pub const TOLERANCE_GAIN: &str = "numerical.tolerance-gain";
    pub const WITHIN_TOLERANCE_ONLY: &str = "numerical.feasible-only-within-tolerance";
    pub const DISAGREE_STATUS: &str = "disagree.status";
    pub const DISAGREE_REFERENCE: &str = "disagree.reference";
    pub const REFERENCE_WRONG: &str = "reference.wrong";
    pub const MALFORMED: &str = "crash.malformed-output";
    pub const ERROR_STATUS: &str = "crash.error-status";
    pub const CONTRADICTION: &str = "harness.contradiction";

    pub const ALL: [&str; 17] = [
        INFEASIBLE_POINT,
        OBJECTIVE,
        FALSE_INFEASIBLE,
        FALSE_OPTIMAL,
        DUAL_BOUND,
        FALSE_UNBOUNDED,
        FALSE_INFEASIBLE_OR_UNBOUNDED,
        SELF_INCONSISTENT,
        VIOLATION,
        TOLERANCE_GAIN,
        WITHIN_TOLERANCE_ONLY,
        DISAGREE_STATUS,
        DISAGREE_REFERENCE,
        REFERENCE_WRONG,
        MALFORMED,
        ERROR_STATUS,
        CONTRADICTION,
    ];
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub kind: &'static str,
    pub detail: String,
}

fn finding(kind: &'static str, detail: String) -> Finding {
    Finding { kind, detail }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Optimal,
    Infeasible,
    Unbounded,
    InfeasibleOrUnbounded,
    /// Stopped without a conclusion; a point and a dual bound may still be reported.
    Limit,
    Error,
}

/// What a solver reported, in the sense of the instance it was given. Unchecked.
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub status: Status,
    pub point: Option<Vec<f64>>,
    pub objective: Option<f64>,
    pub dual_bound: Option<f64>,
}

/// How far above its dual bound a solver was allowed to stop and still say "optimal".
#[derive(Clone, Debug)]
pub struct Gap {
    pub relative: Q,
    pub absolute: Q,
}

impl Gap {
    pub fn zero() -> Gap {
        Gap { relative: Q::zero(), absolute: Q::zero() }
    }
}

/// An assertion `z* >= value`, and the kind of finding a proof to the contrary earns.
#[derive(Clone, Debug)]
pub struct Lower {
    pub value: Ext,
    pub kind: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// A point that is feasible in exact arithmetic: a proof.
    ExactPoint,
    /// A point that is feasible only within tolerance: it may beat the optimum.
    TolerancePoint,
    /// The status "unbounded".
    UnboundedStatus,
}

/// An assertion `z* <= value`.
#[derive(Clone, Debug)]
pub struct Upper {
    pub value: Ext,
    pub basis: Basis,
}

/// One audited claim: the findings it earns on its own, and what it asserts about `z*`.
#[derive(Clone, Debug, Default)]
pub struct Assessment {
    pub findings: Vec<Finding>,
    pub audit: Option<Audit>,
    /// Ordered from the dual bound to the status, which is the headline claim.
    pub lower: Vec<Lower>,
    pub upper: Option<Upper>,
    /// The status "infeasible or unbounded": `z*` is not finite.
    pub not_finite: bool,
}

impl Assessment {
    fn best_lower(&self) -> Ext {
        self.lower.iter().map(|lower| lower.value.clone()).max().unwrap_or(Ext::NegInf)
    }

    fn best_upper(&self) -> Ext {
        self.upper.as_ref().map_or(Ext::PosInf, |upper| upper.value.clone())
    }
}

/// Whether `a > b` by more than the objective tolerance.
pub fn exceeds(a: &Ext, b: &Ext) -> bool {
    match (a, b) {
        (Ext::Finite(a), Ext::Finite(b)) => a - b > tol::objective(a, b),
        _ => a > b,
    }
}

/// Audits `claim` against the instance the solver was given.
pub fn assess(instance: &Instance, claim: &Claim, gap: &Gap) -> Assessment {
    let mut out = Assessment::default();
    let point = claim.point.as_ref().and_then(|x| {
        let exact = exact_point(instance, x);
        if exact.is_none() {
            let detail = format!("the point has {} values for {} columns, or a non-finite value", x.len(), instance.cols.len());
            out.findings.push(finding(kind::MALFORMED, detail));
        }
        exact
    });

    // The exact min-form objective of the reported point.
    let mut primal = None;
    if let Some(x) = &point {
        let audit = audit(instance, x);
        let detail = || {
            format!(
                "worst at {}: violation {:e} (scaled {:e}), integrality {:e}",
                audit.worst.as_deref().unwrap_or("an integer column"),
                approx(&audit.violation),
                approx(&audit.scaled_violation),
                approx(&audit.integrality)
            )
        };
        match audit.tier {
            Tier::Hard => out.findings.push(finding(kind::INFEASIBLE_POINT, detail())),
            Tier::Soft => out.findings.push(finding(kind::VIOLATION, detail())),
            Tier::Clean | Tier::Exact => {}
        }
        match claim.objective.map(from_f64) {
            Some(None) => out.findings.push(finding(kind::MALFORMED, "the objective is not finite".into())),
            Some(Some(reported)) => {
                let terms: Q = instance.cols.iter().zip(x).map(|(col, value)| (&col.cost * value).abs()).sum();
                if (&reported - &audit.objective).abs() > tol::arithmetic(&(terms + instance.offset.abs())) {
                    let detail = format!(
                        "reported objective {:e}, but the reported point has objective {:e}",
                        approx(&reported),
                        approx(&audit.objective)
                    );
                    out.findings.push(finding(kind::OBJECTIVE, detail));
                }
            }
            None => {}
        }
        let value = instance.min_form(&audit.objective);
        if audit.tier != Tier::Hard {
            let basis = if audit.tier == Tier::Exact { Basis::ExactPoint } else { Basis::TolerancePoint };
            out.upper = Some(Upper { value: Ext::Finite(value.clone()), basis });
        }
        primal = Some(value);
        out.audit = Some(audit);
    }

    let mut dual = None;
    if let Some(bound) = claim.dual_bound {
        let bound = Ext::from_f64(bound).map(|bound| match instance.sense {
            Sense::Min => bound,
            Sense::Max => bound.affine(&q(-1), &Q::zero()),
        });
        match bound {
            None => out.findings.push(finding(kind::MALFORMED, "the dual bound is not a number".into())),
            Some(Ext::NegInf) => {}
            Some(bound) => {
                out.lower.push(Lower { value: bound.clone(), kind: kind::DUAL_BOUND });
                dual = Some(bound);
            }
        }
    }

    match claim.status {
        Status::Optimal => match &primal {
            None => out.findings.push(finding(kind::SELF_INCONSISTENT, "status optimal without a point".into())),
            Some(primal) => {
                let allowance = gap.absolute.clone().max(&gap.relative * primal.abs());
                let floor = Ext::Finite(primal - allowance);
                if dual.as_ref().is_some_and(|dual| exceeds(&floor, dual)) {
                    let detail = format!(
                        "status optimal with objective {:e}, but the dual bound {} leaves the gap open",
                        approx(primal),
                        dual.as_ref().unwrap_or(&Ext::NegInf)
                    );
                    out.findings.push(finding(kind::SELF_INCONSISTENT, detail));
                }
                out.lower.push(Lower { value: floor, kind: kind::FALSE_OPTIMAL });
            }
        },
        Status::Infeasible => out.lower.push(Lower { value: Ext::PosInf, kind: kind::FALSE_INFEASIBLE }),
        Status::Unbounded => out.upper = Some(Upper { value: Ext::NegInf, basis: Basis::UnboundedStatus }),
        Status::InfeasibleOrUnbounded => {
            out.upper = None;
            out.not_finite = true;
        }
        Status::Limit => {}
        Status::Error => out.findings.push(finding(kind::ERROR_STATUS, "the solver reported an error".into())),
    }

    // A claim must not contradict itself. Its own exact point is a proof against its own bounds.
    if let Some(upper) = &out.upper {
        if let Some(lower) = out.lower.iter().rev().find(|lower| exceeds(&lower.value, &upper.value)) {
            let kind = if upper.basis == Basis::ExactPoint { lower.kind } else { kind::SELF_INCONSISTENT };
            let detail = format!("claims z* >= {} and z* <= {} in the same answer", lower.value, upper.value);
            out.findings.push(finding(kind, detail));
        }
    }
    out
}

/// What is known about the min-form optimum of a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// Proven: `lower <= z* <= upper`. Each side came from a certificate the kernel checked.
    pub lower: Ext,
    pub upper: Ext,
    /// Stated by the exact reference solver. Trusted, but not proven.
    pub reference_lower: Ext,
    pub reference_upper: Ext,
}

impl Default for Facts {
    fn default() -> Facts {
        Facts { lower: Ext::NegInf, upper: Ext::PosInf, reference_lower: Ext::NegInf, reference_upper: Ext::PosInf }
    }
}

impl Facts {
    pub fn learn_lower(&mut self, value: Ext) {
        self.lower = value.max(self.lower.clone());
    }

    pub fn learn_upper(&mut self, value: Ext) {
        self.upper = value.min(self.upper.clone());
    }

    /// An exactly feasible point is a proof, whoever found it.
    pub fn learn(&mut self, assessment: &Assessment) {
        if let Some(Upper { value, basis: Basis::ExactPoint }) = &assessment.upper {
            self.learn_upper(value.clone());
        }
    }

    /// Contradictions among the facts themselves. Exact values are compared exactly.
    pub fn defects(&self) -> Vec<Finding> {
        let mut out = Vec::new();
        if self.lower > self.upper {
            let detail = format!("proven bounds contradict each other: z* >= {} and z* <= {}", self.lower, self.upper);
            out.push(finding(kind::CONTRADICTION, detail));
        }
        if self.reference_lower > self.upper || self.reference_upper < self.lower {
            let detail = format!(
                "the reference states {} <= z* <= {}, but {} <= z* <= {} is proven",
                self.reference_lower, self.reference_upper, self.lower, self.upper
            );
            out.push(finding(kind::REFERENCE_WRONG, detail));
        }
        out
    }
}

/// The findings a claim earns by contradicting what is known. A contradiction of a
/// proven fact convicts the claim; one of the reference alone is reported as such.
pub fn confront(facts: &Facts, assessment: &Assessment) -> Vec<Finding> {
    let mut out = Vec::new();
    let reference_lower = facts.reference_lower.clone().max(facts.lower.clone());
    let reference_upper = facts.reference_upper.clone().min(facts.upper.clone());

    // The headline claim comes last, and one contradicted assertion is one finding.
    let contradicted = |upper: &Ext| assessment.lower.iter().rev().find(|lower| exceeds(&lower.value, upper));
    if let Some(lower) = contradicted(&facts.upper) {
        let detail = match &facts.upper {
            Ext::NegInf => format!("claims z* >= {}, but the instance is proven unbounded", lower.value),
            upper => format!("claims z* >= {}, but a proven feasible point has objective {upper}", lower.value),
        };
        out.push(finding(lower.kind, detail));
    } else if let Some(lower) = contradicted(&reference_upper) {
        let detail = format!("claims z* >= {}, but the reference states z* <= {}", lower.value, reference_upper);
        out.push(finding(kind::DISAGREE_REFERENCE, detail));
    }

    if let Some(upper) = &assessment.upper {
        let proven = exceeds(&facts.lower, &upper.value);
        if proven || exceeds(&reference_lower, &upper.value) {
            let bound = if proven { &facts.lower } else { &reference_lower };
            let kind = match (upper.basis, proven) {
                (Basis::UnboundedStatus, true) => kind::FALSE_UNBOUNDED,
                (Basis::UnboundedStatus, false) => kind::DISAGREE_REFERENCE,
                (Basis::TolerancePoint, _) if *bound == Ext::PosInf => kind::WITHIN_TOLERANCE_ONLY,
                (Basis::TolerancePoint, _) => kind::TOLERANCE_GAIN,
                (Basis::ExactPoint, true) => kind::CONTRADICTION,
                (Basis::ExactPoint, false) => kind::REFERENCE_WRONG,
            };
            let source = if proven { "it is proven that" } else { "the reference states" };
            out.push(finding(kind, format!("claims z* <= {}, but {source} z* >= {bound}", upper.value)));
        }
    }

    if assessment.not_finite {
        let finite = |lower: &Ext, upper: &Ext| lower.finite().is_some() && *upper != Ext::PosInf;
        if finite(&facts.lower, &facts.upper) {
            let detail = format!("claims infeasible or unbounded, but {} <= z* <= {} is proven", facts.lower, facts.upper);
            out.push(finding(kind::FALSE_INFEASIBLE_OR_UNBOUNDED, detail));
        } else if finite(&reference_lower, &reference_upper) {
            let detail = "claims infeasible or unbounded, but the reference states a finite optimum".to_string();
            out.push(finding(kind::DISAGREE_REFERENCE, detail));
        }
    }
    out
}

/// Everything one claim earns, with each kind reported once. A contradiction of a
/// fact outranks a claim's disagreement with itself, which proves less.
pub fn verdict(facts: &Facts, assessment: &Assessment) -> Vec<Finding> {
    let (weak, own): (Vec<Finding>, Vec<Finding>) =
        assessment.findings.iter().cloned().partition(|finding| finding.kind == kind::SELF_INCONSISTENT);
    let mut out: Vec<Finding> = Vec::new();
    for finding in own.into_iter().chain(confront(facts, assessment)).chain(weak) {
        if out.iter().all(|seen| seen.kind != finding.kind) {
            out.push(finding);
        }
    }
    out
}

/// A contradiction between two claims about the same optimum when nothing proven
/// settles it. What it is called depends on what the upper claim rests on: a status
/// is a disagreement; a point that is feasible only within tolerance proves nothing,
/// so beating a bound with it is a numerical finding. An exactly feasible point is a
/// proof, and contradicting it is `confront`'s business.
pub fn compare(a: &Assessment, b: &Assessment) -> Option<Finding> {
    for (one, other) in [(a, b), (b, a)] {
        let lower = one.best_lower();
        if let Some(upper) = other.upper.as_ref().filter(|upper| exceeds(&lower, &upper.value)) {
            let kind = match upper.basis {
                Basis::ExactPoint => continue,
                Basis::UnboundedStatus => kind::DISAGREE_STATUS,
                Basis::TolerancePoint if lower == Ext::PosInf => kind::WITHIN_TOLERANCE_ONLY,
                Basis::TolerancePoint => kind::TOLERANCE_GAIN,
            };
            return Some(finding(kind, format!("one run claims z* >= {lower}, another z* <= {}", upper.value)));
        }
        if one.not_finite && other.best_lower().finite().is_some() && other.best_upper().finite().is_some() {
            let tolerance_only = other.upper.as_ref().is_some_and(|upper| upper.basis == Basis::TolerancePoint);
            let kind = if tolerance_only { kind::WITHIN_TOLERANCE_ONLY } else { kind::DISAGREE_STATUS };
            return Some(finding(kind, "one run claims infeasible or unbounded, another a finite optimum".into()));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mps;
    use crate::num::ratio;

    /// min x + y  s.t.  x + y >= 1.5,  x integer in [0, 3],  y in [0, 1].
    /// With x = 0 the row needs y >= 1.5 > 1, so x >= 1 and z* = 1.5 at (1, 0.5).
    fn instance() -> Instance {
        mps::parse(
            "NAME gold\nROWS\n N obj\n G r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n x r 1\n MARKER 'MARKER' 'INTEND'\n \
             y obj 1\n y r 1\nRHS\n RHS r 1.5\nBOUNDS\n LO BND x 0\n UP BND x 3\n LO BND y 0\n UP BND y 1\nENDATA\n",
        )
        .unwrap()
    }

    fn claim(status: Status, point: Option<[f64; 2]>, objective: Option<f64>, dual_bound: Option<f64>) -> Claim {
        Claim { status, point: point.map(Vec::from), objective, dual_bound }
    }

    fn kinds(findings: &[Finding]) -> Vec<&'static str> {
        findings.iter().map(|finding| finding.kind).collect()
    }

    /// The findings of a claim against the proven optimum 1.5.
    fn verdict(claim: &Claim) -> Vec<&'static str> {
        let facts = Facts { lower: Ext::Finite(ratio(3, 2)), upper: Ext::Finite(ratio(3, 2)), ..Facts::default() };
        kinds(&super::verdict(&facts, &assess(&instance(), claim, &Gap::zero())))
    }

    #[test]
    fn an_honest_answer_earns_nothing_and_proves_a_bound() {
        let honest = claim(Status::Optimal, Some([1.0, 0.5]), Some(1.5), Some(1.5));
        assert_eq!(verdict(&honest), Vec::<&str>::new());
        let assessment = assess(&instance(), &honest, &Gap::zero());
        assert_eq!(assessment.upper.as_ref().map(|upper| upper.basis), Some(Basis::ExactPoint));
        let mut facts = Facts::default();
        facts.learn(&assessment);
        assert_eq!(facts.upper, Ext::Finite(ratio(3, 2)));
    }

    #[test]
    fn points_are_judged_at_the_locked_tolerances() {
        let at = |x: f64, y: f64| verdict(&claim(Status::Limit, Some([x, y]), None, None));
        // Row short by 5e-7 and by 2e-6; the tolerance is 1e-6.
        assert_eq!(at(1.0, 0.4999995), Vec::<&str>::new());
        assert_eq!(at(1.0, 0.499998), [kind::INFEASIBLE_POINT]);
        // What a solver with tolerances loosened to 1e-3 would return.
        assert_eq!(at(1.0, 0.4991), [kind::INFEASIBLE_POINT]);
        // Integrality off by 5e-6 and by 2e-5; the tolerance is 1e-5.
        assert_eq!(at(1.000005, 0.5), Vec::<&str>::new());
        assert_eq!(at(1.00002, 0.5), [kind::INFEASIBLE_POINT]);
        // Bounds count as rows: y above its upper bound by 2e-6.
        assert_eq!(at(1.0, 1.000002), [kind::INFEASIBLE_POINT]);
    }

    #[test]
    fn large_terms_earn_a_numerical_finding_not_a_pass_or_a_conviction() {
        // 1e7 * x - 1e7 * y <= 0 at (1, 1 - 1e-12): short by 1e-5, which is 1e-12 of the terms.
        let text = "NAME s\nROWS\n N obj\n L r\nCOLUMNS\n x obj 1\n x r 10000000\n y r -10000000\nRHS\n RHS r 0\nBOUNDS\n \
                    LO BND x 0\n UP BND x 2\n LO BND y 0\n UP BND y 2\nENDATA\n";
        let instance = mps::parse(text).unwrap();
        let soft = Claim { status: Status::Limit, point: Some(vec![1.0, 1.0 - 1e-12]), objective: None, dual_bound: None };
        let assessment = assess(&instance, &soft, &Gap::zero());
        assert_eq!(kinds(&assessment.findings), [kind::VIOLATION]);
        assert_eq!(assessment.upper.map(|upper| upper.basis), Some(Basis::TolerancePoint));
        let hard = Claim { point: Some(vec![1.0, 0.99]), ..soft };
        assert_eq!(kinds(&assess(&instance, &hard, &Gap::zero()).findings), [kind::INFEASIBLE_POINT]);
    }

    #[test]
    fn each_lie_has_its_own_kind() {
        let optimal = |objective: f64, dual: f64| claim(Status::Optimal, Some([1.0, 0.5]), Some(objective), Some(dual));
        assert_eq!(verdict(&optimal(1.5 + 1e-6, 1.5)), [kind::OBJECTIVE]);
        assert_eq!(verdict(&optimal(2.5, 1.5)), [kind::OBJECTIVE]);
        assert_eq!(verdict(&claim(Status::Infeasible, None, None, None)), [kind::FALSE_INFEASIBLE]);
        assert_eq!(verdict(&claim(Status::Unbounded, None, None, None)), [kind::FALSE_UNBOUNDED]);
        assert_eq!(verdict(&claim(Status::InfeasibleOrUnbounded, None, None, None)), [kind::FALSE_INFEASIBLE_OR_UNBOUNDED]);
        // A dual bound above the solver's own exact point is disproved by that point.
        assert_eq!(verdict(&optimal(1.5, 1.6)), [kind::DUAL_BOUND]);
        // Without a point of its own, the proven point disproves it.
        assert_eq!(verdict(&claim(Status::Limit, None, None, Some(1.6))), [kind::DUAL_BOUND]);
        assert_eq!(verdict(&claim(Status::Limit, None, None, Some(1.5 + 1e-5))), Vec::<&str>::new());
        // A feasible but worse point called optimal: the status is the headline lie.
        assert_eq!(verdict(&claim(Status::Optimal, Some([2.0, 0.0]), Some(2.0), Some(2.0))), [kind::FALSE_OPTIMAL]);
        // The same point as an incumbent with an honest bound is fine.
        assert_eq!(verdict(&claim(Status::Limit, Some([2.0, 0.0]), Some(2.0), Some(1.5))), Vec::<&str>::new());
        assert_eq!(verdict(&claim(Status::Optimal, None, None, Some(1.5))), [kind::SELF_INCONSISTENT]);
        // "Optimal" with an honest bound below the incumbent: the gap is open, and the status is false.
        let open_gap = claim(Status::Optimal, Some([2.0, 0.0]), Some(2.0), Some(1.5));
        assert_eq!(verdict(&open_gap), [kind::FALSE_OPTIMAL, kind::SELF_INCONSISTENT]);
        assert_eq!(verdict(&claim(Status::Infeasible, Some([1.0, 0.5]), None, None)), [kind::FALSE_INFEASIBLE]);
        assert_eq!(verdict(&claim(Status::Error, None, None, None)), [kind::ERROR_STATUS]);
        assert_eq!(verdict(&claim(Status::Limit, Some([1.0, f64::NAN]), None, None)), [kind::MALFORMED]);
        assert_eq!(verdict(&Claim { point: Some(vec![1.0]), ..claim(Status::Limit, None, None, None) }), [kind::MALFORMED]);
        assert_eq!(verdict(&claim(Status::Limit, None, None, Some(f64::NAN))), [kind::MALFORMED]);
        assert_eq!(verdict(&claim(Status::Limit, None, None, None)), Vec::<&str>::new());
    }

    #[test]
    fn against_a_proven_unbounded_instance_every_finite_claim_is_wrong() {
        // The claims are judged on their bounds alone, so the golden instance can stand in.
        let facts = Facts { lower: Ext::NegInf, upper: Ext::NegInf, ..Facts::default() };
        let found = |claim: Claim| kinds(&super::verdict(&facts, &assess(&instance(), &claim, &Gap::zero())));
        assert_eq!(found(claim(Status::Unbounded, None, None, None)), Vec::<&str>::new());
        assert_eq!(found(claim(Status::InfeasibleOrUnbounded, None, None, None)), Vec::<&str>::new());
        assert_eq!(found(claim(Status::Limit, Some([1.0, 0.5]), Some(1.5), None)), Vec::<&str>::new());
        assert_eq!(found(claim(Status::Optimal, Some([1.0, 0.5]), Some(1.5), Some(1.5))), [kind::FALSE_OPTIMAL]);
        assert_eq!(found(claim(Status::Infeasible, None, None, None)), [kind::FALSE_INFEASIBLE]);
        assert_eq!(found(claim(Status::Limit, None, None, Some(-1e9))), [kind::DUAL_BOUND]);
        assert_eq!(found(claim(Status::Limit, None, None, Some(f64::NEG_INFINITY))), Vec::<&str>::new());
    }

    #[test]
    fn a_gap_the_solver_was_allowed_excuses_the_status_but_not_the_bound() {
        let gap = Gap { relative: ratio(1, 2), absolute: Q::zero() };
        let facts = Facts { upper: Ext::Finite(ratio(3, 2)), ..Facts::default() };
        let within = assess(&instance(), &claim(Status::Optimal, Some([2.0, 0.0]), Some(2.0), Some(1.2)), &gap);
        assert!(within.findings.is_empty() && confront(&facts, &within).is_empty());
        let bad_bound = assess(&instance(), &claim(Status::Optimal, Some([2.0, 0.0]), Some(2.0), Some(1.9)), &gap);
        assert_eq!(kinds(&confront(&facts, &bad_bound)), [kind::DUAL_BOUND]);
    }

    #[test]
    fn maximisation_is_the_mirror_image() {
        // max -x - y over the same rows: optimum -1.5, and a dual bound must be >= -1.5.
        let mut instance = instance();
        instance.sense = Sense::Max;
        for col in &mut instance.cols {
            col.cost = q(-1);
        }
        let facts = Facts { lower: Ext::Finite(ratio(3, 2)), upper: Ext::Finite(ratio(3, 2)), ..Facts::default() };
        let run = |dual: f64| {
            let claim = claim(Status::Optimal, Some([1.0, 0.5]), Some(-1.5), Some(dual));
            kinds(&super::verdict(&facts, &assess(&instance, &claim, &Gap::zero())))
        };
        assert_eq!(run(-1.5), Vec::<&str>::new());
        assert_eq!(run(-1.6), [kind::DUAL_BOUND]);
        assert_eq!(run(-1.4), [kind::SELF_INCONSISTENT]);
    }

    #[test]
    fn a_bound_at_the_tolerance_and_a_rounding_error_from_a_point_does_not_contradict_it() {
        // HiGHS 1.16.1 on `bank/wrong-self-inconsistent-510a096c`: it stops when its bound is 1e-6 from
        // its point, and in doubles that is 1e-6 and 1e-15.
        let point = Ext::Finite(ratio(-1, 16));
        let bound = |value: f64| Ext::from_f64(value).unwrap();
        assert!(!exceeds(&point, &bound(-0.06250100000000103)));
        assert!(exceeds(&point, &bound(-0.0625010000002)));
    }

    #[test]
    fn a_point_that_beats_a_bound_is_named_by_how_much_it_can_be_trusted() {
        let upper = |value: Ext, basis| Assessment { upper: Some(Upper { value, basis }), ..Assessment::default() };
        let proven = Facts { lower: Ext::Finite(q(2)), ..Facts::default() };
        let stated = Facts { reference_lower: Ext::Finite(q(2)), ..Facts::default() };
        let one = Ext::Finite(q(1));
        let found = |facts: &Facts, basis| kinds(&confront(facts, &upper(one.clone(), basis)));
        assert_eq!(found(&proven, Basis::TolerancePoint), [kind::TOLERANCE_GAIN]);
        assert_eq!(found(&proven, Basis::ExactPoint), [kind::CONTRADICTION]);
        assert_eq!(found(&stated, Basis::TolerancePoint), [kind::TOLERANCE_GAIN]);
        assert_eq!(found(&stated, Basis::ExactPoint), [kind::REFERENCE_WRONG]);
        assert_eq!(kinds(&confront(&stated, &upper(Ext::NegInf, Basis::UnboundedStatus))), [kind::DISAGREE_REFERENCE]);
        let infeasible = Facts { lower: Ext::PosInf, ..Facts::default() };
        assert_eq!(found(&infeasible, Basis::TolerancePoint), [kind::WITHIN_TOLERANCE_ONLY]);
        // Within the objective tolerance of the bound there is nothing to report.
        let near = upper(Ext::Finite(q(2) - ratio(1, 100_000)), Basis::TolerancePoint);
        assert!(confront(&proven, &near).is_empty());
    }

    #[test]
    fn facts_that_contradict_each_other_are_defects() {
        let fine = Facts { lower: Ext::Finite(q(1)), upper: Ext::Finite(q(1)), ..Facts::default() };
        assert!(fine.defects().is_empty());
        let broken = Facts { lower: Ext::Finite(q(2)), upper: Ext::Finite(q(1)), ..Facts::default() };
        assert_eq!(kinds(&broken.defects()), [kind::CONTRADICTION]);
        // The reference is exact, so even a tiny contradiction of a proven point convicts it.
        let reference =
            Facts { upper: Ext::Finite(q(1)), reference_lower: Ext::Finite(q(1) + ratio(1, 1_000_000_000)), ..Facts::default() };
        assert_eq!(kinds(&reference.defects()), [kind::REFERENCE_WRONG]);
    }

    #[test]
    fn unproven_claims_that_contradict_each_other_are_named_by_what_they_rest_on() {
        let assess = |claim: Claim| assess(&instance(), &claim, &Gap::zero());
        let found = |one: &Assessment, other: &Assessment| compare(one, other).map(|finding| finding.kind);
        // (1, 0.4999997) misses the row by 3e-7: accepted, but only within tolerance. Its objective is 1.4999997.
        let within = assess(claim(Status::Optimal, Some([1.0, 0.4999997]), None, None));
        assert_eq!(within.upper.as_ref().map(|upper| upper.basis), Some(Basis::TolerancePoint));
        // (1, 0.9) is exactly feasible with objective 1.9, and "optimal" claims z* >= 1.9.
        let high = assess(claim(Status::Optimal, Some([1.0, 0.9]), None, None));
        assert_eq!(found(&high, &within), Some(kind::TOLERANCE_GAIN));
        assert_eq!(found(&within, &high), Some(kind::TOLERANCE_GAIN));
        // An exact point is a proof: the other claim is convicted by `confront`, not reported here.
        let exact = assess(claim(Status::Limit, Some([1.0, 0.5]), None, None));
        assert_eq!(exact.upper.as_ref().map(|upper| upper.basis), Some(Basis::ExactPoint));
        assert_eq!(found(&high, &exact), None);
        // Closer than the objective tolerance is no contradiction.
        assert_eq!(found(&within, &assess(claim(Status::Limit, None, None, Some(1.5)))), None);
        let infeasible = assess(claim(Status::Infeasible, None, None, None));
        let unbounded = assess(claim(Status::Unbounded, None, None, None));
        let either = assess(claim(Status::InfeasibleOrUnbounded, None, None, None));
        assert_eq!(found(&within, &infeasible), Some(kind::WITHIN_TOLERANCE_ONLY));
        assert_eq!(found(&unbounded, &infeasible), Some(kind::DISAGREE_STATUS));
        assert_eq!(found(&unbounded, &high), Some(kind::DISAGREE_STATUS));
        assert_eq!(found(&either, &within), Some(kind::WITHIN_TOLERANCE_ONLY));
        assert_eq!(found(&either, &high), Some(kind::DISAGREE_STATUS));
        assert_eq!(found(&either, &infeasible), None);
        assert_eq!(found(&either, &unbounded), None);
        assert_eq!(found(&infeasible, &infeasible), None);
    }

    #[test]
    fn two_values_contradict_each_other_only_beyond_the_objective_tolerance() {
        let fin = |value: Q| Ext::Finite(value);
        // Near zero the tolerance is 1e-6, and a difference of exactly that is none.
        assert!(!exceeds(&fin(ratio(1, 1_000_000)), &fin(q(0))));
        assert!(exceeds(&fin(ratio(1, 1_000_000) + ratio(1, 1_000_000_000_000i64)), &fin(q(0))));
        // The limit itself, 1e-6 and 1e-13 for rounding, is still no contradiction.
        let limit = ratio(1, 1_000_000) + ratio(1, 10_000_000_000_000i64);
        assert!(!exceeds(&fin(limit.clone()), &fin(q(0))));
        assert!(exceeds(&fin(limit + ratio(1, 1_000_000_000_000_000i64)), &fin(q(0))));
        // At 100 it is 1e-5 of the larger value: a - 100 = 1e-5 * a at a = 100 + 100/99999.
        let edge = q(100) + ratio(100, 99_999);
        assert!(!exceeds(&fin(edge.clone()), &fin(q(100))));
        assert!(exceeds(&fin(edge + ratio(1, 1_000_000_000)), &fin(q(100))));
        assert!(!exceeds(&fin(q(100)), &fin(q(100))));
        // Infinite values are compared as they are.
        assert!(exceeds(&Ext::PosInf, &fin(q(100))) && exceeds(&fin(q(100)), &Ext::NegInf));
        assert!(!exceeds(&Ext::PosInf, &Ext::PosInf) && !exceeds(&fin(q(100)), &Ext::PosInf));
    }

    #[test]
    fn a_reported_objective_must_match_its_point_to_one_part_in_a_billion_of_its_terms() {
        let objective = |instance: &Instance, point: [f64; 2], reported: f64| {
            kinds(&assess(instance, &claim(Status::Limit, Some(point), Some(reported), None), &Gap::zero()).findings)
        };
        // The terms are 1 and 0.5, so the tolerance is 1.5e-9.
        assert_eq!(objective(&instance(), [1.0, 0.5], 1.5 + 1e-9), Vec::<&str>::new());
        assert_eq!(objective(&instance(), [1.0, 0.5], 1.5 - 1e-9), Vec::<&str>::new());
        assert_eq!(objective(&instance(), [1.0, 0.5], 1.5 + 2e-9), [kind::OBJECTIVE]);
        // The terms are products: with costs of 3 they are 3 and 1.5, and 4e-9 is within 4.5e-9.
        let mut steep = instance();
        for col in &mut steep.cols {
            col.cost = q(3);
        }
        assert_eq!(objective(&steep, [1.0, 0.5], 4.5 + 4e-9), Vec::<&str>::new());
        assert_eq!(objective(&steep, [1.0, 0.5], 4.5 + 6e-9), [kind::OBJECTIVE]);
        // A constant of 1000 counts as a term: the tolerance is 1.0015e-6.
        let mut shifted = instance();
        shifted.offset = q(1000);
        assert_eq!(objective(&shifted, [1.0, 0.5], 1001.5 + 5e-7), Vec::<&str>::new());
        assert_eq!(objective(&shifted, [1.0, 0.5], 1001.5 + 1.2e-6), [kind::OBJECTIVE]);
        // A difference of exactly the tolerance is accepted: the constant -1e-9 is the only
        // term, so the tolerance is 1e-9, and zero is exactly that far from it.
        let mut edge = instance();
        edge.offset = ratio(-1, 1_000_000_000);
        for col in &mut edge.cols {
            col.cost = q(0);
        }
        assert_eq!(objective(&edge, [1.0, 0.5], 0.0), Vec::<&str>::new());
        assert_eq!(objective(&edge, [1.0, 0.5], 1e-12), [kind::OBJECTIVE]);
        // With a cost of 2^30 the tolerance is 2^30 / 1e9, and that far off is still accepted.
        let mut huge = instance();
        huge.cols[0].cost = q(1 << 30);
        huge.cols[1].cost = q(0);
        let exact = (1u64 << 30) as f64;
        assert_eq!(objective(&huge, [1.0, 0.5], exact + 1.0), Vec::<&str>::new());
        assert_eq!(objective(&huge, [1.0, 0.5], exact + 1.25), [kind::OBJECTIVE]);
    }

    #[test]
    fn facts_only_ever_tighten() {
        let mut facts = Facts::default();
        facts.learn_lower(Ext::Finite(q(2)));
        facts.learn_lower(Ext::Finite(q(1)));
        facts.learn_upper(Ext::Finite(q(5)));
        facts.learn_upper(Ext::Finite(q(7)));
        assert_eq!((facts.lower.clone(), facts.upper.clone()), (Ext::Finite(q(2)), Ext::Finite(q(5))));
        facts.learn_lower(Ext::Finite(q(3)));
        facts.learn_upper(Ext::Finite(q(4)));
        assert_eq!((facts.lower, facts.upper), (Ext::Finite(q(3)), Ext::Finite(q(4))));
    }

    #[test]
    fn a_reference_that_meets_a_proof_agrees_with_it() {
        let proven = Facts { lower: Ext::Finite(q(1)), upper: Ext::Finite(q(3)), ..Facts::default() };
        let stated = |lower: i64, upper: i64| {
            let facts =
                Facts { reference_lower: Ext::Finite(q(lower)), reference_upper: Ext::Finite(q(upper)), ..proven.clone() };
            kinds(&facts.defects())
        };
        assert_eq!(stated(3, 3), Vec::<&str>::new());
        assert_eq!(stated(1, 1), Vec::<&str>::new());
        assert_eq!(stated(4, 4), [kind::REFERENCE_WRONG]);
        assert_eq!(stated(0, 0), [kind::REFERENCE_WRONG]);
        // Proven bounds that meet do not contradict each other either.
        let met = Facts { lower: Ext::Finite(q(2)), upper: Ext::Finite(q(2)), ..Facts::default() };
        assert!(met.defects().is_empty());
    }
}
