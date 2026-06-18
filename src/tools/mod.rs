//! Tool registry — builds the master list of all categories.

pub mod types;
pub mod recon;
pub mod capture;
pub mod attack;
pub mod analysis;
pub mod utilities;

use types::Category;

/// Returns all five categories in display order.
pub fn build_registry() -> Vec<&'static Category> {
    vec![
        &recon::RECON,
        &capture::CAPTURE,
        &attack::ATTACK,
        &analysis::ANALYSIS,
        &utilities::UTILITIES,
    ]
}
