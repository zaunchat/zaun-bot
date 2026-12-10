//! [`Members`]: every member, a page at a time.

use crate::host::community;
use crate::types::{HostError, Id, Member};

/// Every member, from [`MemberManager::list`](crate::MemberManager::list) or [`MemberManager::with_role`](crate::MemberManager::with_role).
#[derive(Debug)]
pub struct Members {
    role: Option<Id>,
    page: Vec<Member>,
    after: Option<Id>,
    done: bool,
}

impl Members {
    pub(super) const fn new(role: Option<Id>) -> Self {
        Self {
            role,
            page: Vec::new(),
            after: None,
            done: false,
        }
    }
}

impl Iterator for Members {
    type Item = Result<Member, HostError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.page.is_empty() && !self.done {
            let after = self.after.as_deref();
            let page = match &self.role {
                Some(role) => community::members_with_role(role, after, 100),
                None => community::list_members(after, 100),
            };
            match page {
                Ok(mut page) => {
                    self.done = page.len() < 100;
                    self.after = page.last().map(|m| m.member_id.clone());
                    page.reverse();
                    self.page = page;
                }
                Err(e) => {
                    self.done = true;
                    return Some(Err(e));
                }
            }
        }
        self.page.pop().map(Ok)
    }
}
