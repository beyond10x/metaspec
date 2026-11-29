//! The search over the documents of a pack (see `architecture-decision-record:shared-search`):
//! metaspec implements no rule and no simulation; every value it compares comes from the pack's
//! tool, read by the manifest's adapter.
//!
//! [`score`]: the score of one document from the `check` adapter, and the verdict per KPI of a
//! candidate's score against a reference's.
//!
//! [`result`]: the result of a search, `metaspec-result/1`, and the patch of a variant,
//! `metaspec-patch/1`.

pub mod result;
pub mod score;
pub mod space;
