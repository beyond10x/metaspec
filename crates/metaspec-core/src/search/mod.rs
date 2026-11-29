//! The search over the documents of a pack (see `architecture-decision-record:shared-search`):
//! metaspec implements no rule and no simulation; every value it compares comes from the pack's
//! tool, read by the manifest's adapter.
//!
//! [`score`]: the score of one document from the `check` adapter, and the verdict per KPI of a
//! candidate's score against a reference's.
//!
//! [`result`]: the result of a search, `metaspec-result/1`, and the patch of a variant,
//! `metaspec-patch/1`.
//!
//! [`order`]: the order of candidates, dominance, and the `front` and `best` of a result.
//!
//! [`run`]: one search run, its scoring path, its stop reasons and bounded enumeration;
//! [`rng`]: its random stream.
//!
//! [`climb`]: hill climbing over the [`neighbours`] of a point, moving by the order.
//!
//! [`beam`]: beam search, the front of each round's neighbours as the next beam.
//!
//! [`simulate`]: the score of one document with the KPI values of the pack's simulation.
//!
//! [`batch`]: the candidates of a search scored in groups, one run per verb, when the manifest
//! declares a `batch`.

pub mod batch;
pub mod beam;
pub mod climb;
pub mod neighbours;
pub mod order;
pub mod result;
pub mod rng;
pub mod run;
pub mod score;
pub mod simulate;
pub mod space;
