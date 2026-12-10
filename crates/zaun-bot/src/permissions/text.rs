//! `Display` (`"SEND_MESSAGES | EMBED_LINKS"`) and `FromStr` (decimal, or names).

use core::fmt;
use core::str::FromStr;

use super::Permissions;

/// Prints the protocol names of the bits set, lowest first, joined by ` | `; unknown bits as
/// one hexadecimal number; `NONE` when empty. `{:#}` prints the decimal string the wire uses.
impl fmt::Display for Permissions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            return write!(f, "{}", self.bits());
        }
        if self.is_empty() {
            return f.write_str("NONE");
        }
        let mut first = true;
        let mut sep = |f: &mut fmt::Formatter<'_>| {
            let s = if first { "" } else { " | " };
            first = false;
            f.write_str(s)
        };
        for (name, _) in self.iter() {
            sep(f)?;
            f.write_str(name)?;
        }
        let unknown = self.unknown();
        if !unknown.is_empty() {
            sep(f)?;
            write!(f, "{:#x}", unknown.bits())?;
        }
        Ok(())
    }
}

/// Why a text is not a permission set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsePermissionsError {
    /// The part that is neither a number nor a known name.
    pub part: String,
}

impl fmt::Display for ParsePermissionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown permission `{}`", self.part)
    }
}

impl std::error::Error for ParsePermissionsError {}

/// Parses the forms permissions come in: the wire's decimal string (`"262144"`), a
/// hexadecimal number (`"0x40000"`), or names (`"MANAGE_MESSAGES | BAN_MEMBERS"`, also with
/// `,` or `+` between them, any case). `NONE` and the empty text are the empty set.
impl FromStr for Permissions {
    type Err = ParsePermissionsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut out = Self::NONE;
        for part in s.split(['|', ',', '+']).map(str::trim) {
            if part.is_empty() || part.eq_ignore_ascii_case("NONE") {
                continue;
            }
            let hex = part
                .strip_prefix("0x")
                .or_else(|| part.strip_prefix("0X"))
                .map(|h| u64::from_str_radix(h, 16));
            let bits = match hex {
                Some(h) => h.ok(),
                None => part.parse::<u64>().ok(),
            };
            let p = bits
                .map(Self::from_bits)
                .or_else(|| Self::from_name(part))
                .ok_or_else(|| ParsePermissionsError {
                    part: part.to_owned(),
                })?;
            out.insert(p);
        }
        Ok(out)
    }
}

/// `"MANAGE_MESSAGES"` → `"Manage Messages"`.
pub(super) fn title_case(name: &str) -> String {
    let words: Vec<String> = name
        .split('_')
        .map(|w| {
            let lower = w.to_ascii_lowercase();
            let mut chars = lower.chars();
            chars.next().map_or_else(String::new, |c| {
                c.to_ascii_uppercase().to_string() + chars.as_str()
            })
        })
        .collect();
    words.join(" ")
}
