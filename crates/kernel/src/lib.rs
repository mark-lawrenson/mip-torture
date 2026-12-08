//! The trusted core of mip-torture. Everything that decides whether a solver is
//! wrong lives here, in exact rational arithmetic, with no I/O and no unsafe code.
#![forbid(unsafe_code)]

pub mod audit;
pub mod cert;
pub mod model;
pub mod mps;
pub mod num;
pub mod rules;
pub mod tol;
