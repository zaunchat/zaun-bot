//! The fake host's 1.1 administration interfaces (see [`super`]).
#![allow(clippy::wildcard_imports, hidden_glob_reexports, missing_docs)]

use super::{default as d, fake_fns};

pub mod roles {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::roles::*;
    use crate::types::{HostError, Role};
    fake_fns! { "roles":
        fn create(role: &NewRole) -> Result<Role, HostError> = d::missing;
        fn edit(role_id: &str, edit: &RoleEdit) -> Result<Role, HostError> = d::missing;
        fn delete(role_id: &str) -> Result<(), HostError> = d::unit;
        fn reorder(positions: &[RolePosition]) -> Result<(), HostError> = d::unit;
    }
}

pub mod invites {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::invites::*;
    use crate::types::HostError;
    fake_fns! { "invites":
        fn create(invite: &NewInvite) -> Result<CreatedInvite, HostError> = d::missing;
        fn list(after: Option<&str>, limit: u32) -> Result<Vec<InviteDetails>, HostError> = d::empty;
        fn revoke(invite_id: &str) -> Result<(), HostError> = d::unit;
        fn uses(invite_id: &str, after: Option<&str>, limit: u32) -> Result<Vec<InviteMember>, HostError> = d::empty;
    }
}

pub mod automod {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::automod::*;
    use crate::types::HostError;
    fake_fns! { "automod":
        fn list() -> Result<Vec<AutomodRule>, HostError> = d::empty;
        fn create(rule: &NewAutomodRule) -> Result<AutomodRule, HostError> = d::missing;
        fn edit(rule_id: &str, edit: &AutomodRuleEdit) -> Result<AutomodRule, HostError> = d::missing;
        fn delete(rule_id: &str) -> Result<(), HostError> = d::unit;
    }
}

pub mod expressions {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::expressions::*;
    use crate::types::HostError;
    fake_fns! { "expressions":
        fn list() -> Result<Vec<Expression>, HostError> = d::empty;
        fn create(expression: &NewExpression) -> Result<Expression, HostError> = d::missing;
        fn edit(expression_id: &str, edit: &ExpressionEdit) -> Result<Expression, HostError> = d::missing;
        fn delete(expression_id: &str) -> Result<(), HostError> = d::unit;
    }
}

pub mod search {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::search::*;
    use crate::types::HostError;
    fake_fns! { "search":
        fn messages(query: &SearchQuery) -> Result<SearchPage, HostError> = d::missing;
    }
}

pub mod community_settings {
    use super::{d, fake_fns};
    pub use crate::bindings::zaun::bot::community_settings::*;
    use crate::types::HostError;
    fake_fns! { "community_settings":
        fn get() -> Result<CommunityInfo, HostError> = d::missing;
        fn edit(edit: &CommunityEdit) -> Result<CommunityInfo, HostError> = d::missing;
    }
}
