//! A case: an instance together with what is proven about it.

use mt_kernel::audit::{audit, Tier};
use mt_kernel::cert::{dual_bound, enumerate, proves_infeasible, proves_unbounded, separable_bound, Enumerated};
use mt_kernel::model::Instance;
use mt_kernel::mps;
use mt_kernel::num::{parse_rational, Ext, Q};
use mt_kernel::rules::Facts;
use num_traits::Zero;
use serde_json::{json, Value};

/// Pure integer instances with at most this many points are solved by enumeration.
const ENUMERATION_LIMIT: u64 = 4096;

/// The same for one block of a relaxation that falls apart.
pub const BLOCK_LIMIT: u64 = 4096;

/// What a generator knows by construction. Nothing here is believed until the kernel has checked it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Certificates {
    /// A feasible point.
    pub point: Option<Vec<Q>>,
    /// Row multipliers that bound the optimum by weak duality.
    pub dual: Option<Vec<Q>>,
    /// Row multipliers that prove infeasibility.
    pub farkas: Option<Vec<Q>>,
    /// A direction that, from the feasible point, improves the objective without end.
    pub ray: Option<Vec<Q>>,
    /// Rows to leave out, after which the columns fall into blocks small enough to enumerate.
    pub relaxed: Option<Vec<bool>>,
}

impl Certificates {
    /// What the certificates prove about `instance`. A certificate the kernel
    /// rejects is an error: whoever produced it was wrong.
    pub fn facts(&self, instance: &Instance) -> Result<Facts, String> {
        let mut facts = Facts::default();
        facts.learn_lower(dual_bound(instance, &vec![Q::zero(); instance.rows.len()]));
        if let Some(point) = &self.point {
            if point.len() != instance.cols.len() {
                return Err("the planted point has the wrong length".into());
            }
            let audit = audit(instance, point);
            if audit.tier != Tier::Exact {
                return Err(format!("the planted point is not feasible (worst at {:?})", audit.worst));
            }
            facts.learn_upper(Ext::Finite(instance.min_form(&audit.objective)));
        }
        if let Some(dual) = &self.dual {
            facts.learn_lower(dual_bound(instance, dual));
        }
        if let Some(relaxed) = &self.relaxed {
            let bound = separable_bound(instance, relaxed, BLOCK_LIMIT);
            if bound == Ext::NegInf {
                return Err("the relaxation does not fall into blocks that can be enumerated".into());
            }
            facts.learn_lower(bound);
        }
        if let Some(ray) = &self.ray {
            if self.point.is_none() || !proves_unbounded(instance, ray) {
                return Err("the ray does not prove unboundedness".into());
            }
            facts.learn_upper(Ext::NegInf);
        }
        if let Some(farkas) = &self.farkas {
            if !proves_infeasible(instance, farkas) {
                return Err("the Farkas multipliers do not prove infeasibility".into());
            }
            facts.learn_lower(Ext::PosInf);
        }
        Ok(facts)
    }

    /// Each certificate as a list of rationals in text, or null.
    pub fn to_json(&self) -> Value {
        let rationals = |values: &Option<Vec<Q>>| {
            values.as_ref().map_or(Value::Null, |values| values.iter().map(|value| json!(value.to_string())).collect())
        };
        json!({
            "point": rationals(&self.point),
            "dual": rationals(&self.dual),
            "farkas": rationals(&self.farkas),
            "ray": rationals(&self.ray),
            "relaxed": self.relaxed,
        })
    }

    /// Reads what `to_json` wrote. Nothing read here is believed until the kernel has checked it.
    pub fn from_json(value: &Value) -> Result<Certificates, String> {
        let rationals = |key: &str| match &value[key] {
            Value::Array(values) => {
                let parse =
                    |value: &Value| value.as_str().and_then(parse_rational).ok_or_else(|| format!("bad certificate {key}"));
                values.iter().map(parse).collect::<Result<Vec<Q>, String>>().map(Some)
            }
            _ => Ok(None),
        };
        Ok(Certificates {
            point: rationals("point")?,
            dual: rationals("dual")?,
            farkas: rationals("farkas")?,
            ray: rationals("ray")?,
            relaxed: value["relaxed"].as_array().map(|flags| flags.iter().map(|flag| flag == &json!(true)).collect()),
        })
    }
}

#[derive(Clone, Debug)]
pub struct Case {
    pub family: String,
    pub instance: Instance,
    pub certificates: Certificates,
    pub facts: Facts,
}

impl Case {
    pub fn certify(family: &str, instance: Instance, mut certificates: Certificates) -> Result<Case, String> {
        // Every instance must be expressible as MPS text, which is its specification.
        mps::write(&instance)?;
        let mut facts = certificates.facts(&instance)?;
        match enumerate(&instance, ENUMERATION_LIMIT) {
            Some(Enumerated::Optimal { point, value }) => {
                facts.learn_upper(Ext::Finite(value.clone()));
                facts.learn_lower(Ext::Finite(value));
                certificates.point.get_or_insert(point);
            }
            Some(Enumerated::Infeasible) => facts.learn_lower(Ext::PosInf),
            None => {}
        }
        if let Some(defect) = facts.defects().first() {
            return Err(format!("the certificates of a {family} case contradict each other: {}", defect.detail));
        }
        Ok(Case { family: family.to_string(), instance, certificates, facts })
    }
}
