//! The quality measures of every pack: metaspec's own KPI catalogue of them, and each measure.
//! One module per story of the quality initiative, each filled by its story only; a test
//! module's filter is `quality::<module>`.

mod catalogue;
mod catalogue_adversary;
mod conformance;
mod drift;
mod grounding;
mod grounding_adversary;
mod kpis;
mod kpis_adversary;
mod layering;
mod layering_adversary;
mod metadata;
mod metadata_adversary;
mod mutation;
mod ratchet;
mod ratchet_adversary;
mod refusal;
mod rules;
mod spec;
mod spec_adversary;
mod tunability;
mod tunability_adversary;
mod tunability_broken_adversary;
mod values;
mod values_adversary;
