// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Resource addresses, `croft://<device>/<project>/<path>` (ADR-58). Views and sprouts name
//! files only this way; OS paths stay inside the core.

use std::fmt;
use std::str::FromStr;

/// The device every address names until remote projects (R1).
pub const LOCAL: &str = "local";

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AddressError {
    #[error("not a croft:// address")]
    NotAnAddress,
    #[error("an address can't leave its project")]
    Climbs,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    device: String,
    project: String,
    path: String,
}

impl Address {
    #[must_use]
    pub fn device(&self) -> &str {
        &self.device
    }

    #[must_use]
    pub fn project(&self) -> &str {
        &self.project
    }

    /// The path inside the project, without a leading or trailing slash; empty for the root.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    #[must_use]
    pub fn is_local(&self) -> bool {
        self.device == LOCAL
    }
}

impl FromStr for Address {
    type Err = AddressError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (device, rest) = text
            .strip_prefix("croft://")
            .and_then(|rest| rest.split_once('/'))
            .ok_or(AddressError::NotAnAddress)?;
        let (project, path) = rest.split_once('/').unwrap_or((rest, ""));
        if device.is_empty() || project.is_empty() {
            return Err(AddressError::NotAnAddress);
        }
        // A backslash is a separator on Windows, so it could climb there.
        if rest.contains(['\\', '\0']) || project == ".." || path.split('/').any(|p| p == "..") {
            return Err(AddressError::Climbs);
        }
        let parts: Vec<&str> = path
            .split('/')
            .filter(|part| !matches!(*part, "" | "."))
            .collect();
        Ok(Self {
            device: device.to_owned(),
            project: project.to_owned(),
            path: parts.join("/"),
        })
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "croft://{}/{}/{}", self.device, self.project, self.path)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn fr_80_an_address_with_a_device_round_trips() {
        for (text, device, project, path) in [
            ("croft://local/p1/", LOCAL, "p1", ""),
            ("croft://local/p1/notes/a.md", LOCAL, "p1", "notes/a.md"),
            ("croft://vps-1/p1/a b/é.txt", "vps-1", "p1", "a b/é.txt"),
        ] {
            let address: Address = text.parse().unwrap();
            assert_eq!(address.device(), device, "{text}");
            assert_eq!(address.project(), project, "{text}");
            assert_eq!(address.path(), path, "{text}");
            assert_eq!(address.is_local(), device == LOCAL, "{text}");
            assert_eq!(address.to_string(), text);
        }
    }

    #[test]
    fn fr_80_one_resource_is_written_one_way() {
        for text in ["croft://local/p1/a/b", "croft://local/p1//a/./b/"] {
            let address: Address = text.parse().unwrap();
            assert_eq!(address.to_string(), "croft://local/p1/a/b", "{text}");
        }
        let root: Address = "croft://local/p1".parse().unwrap();
        assert_eq!(root.to_string(), "croft://local/p1/");
    }

    #[test]
    fn fr_80_what_is_not_an_address_in_a_project_is_refused() {
        use AddressError::{Climbs, NotAnAddress};
        for (text, expected) in [
            ("/Users/me/a.md", NotAnAddress),
            ("file:///etc/hosts", NotAnAddress),
            ("croft://local", NotAnAddress),
            ("croft:///p1/a", NotAnAddress),
            ("croft://local//a", NotAnAddress),
            ("croft://local/p1/../p2/a", Climbs),
            ("croft://local/p1/a\\..\\b", Climbs),
            ("croft://local/p1/a\0b", Climbs),
        ] {
            assert_eq!(text.parse::<Address>(), Err(expected), "{text:?}");
        }
    }
}
