use crate::Error;
use crate::rules::RulesProfileId;
use crate::rules::profile::RulesProfile;
use crate::rules::standard::StandardRules;

/// Finds the rules profile an id names.
pub struct RulesRegistry;

impl RulesRegistry {
    /// The profile `id` names.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownRulesProfile`] for an id without one (none today: every id has one).
    pub fn get(id: RulesProfileId) -> Result<&'static dyn RulesProfile, Error> {
        match id {
            RulesProfileId::Standard => Ok(&StandardRules),
        }
    }
}
