// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! The `secrets` namespace (L2-4d): the OS keychain, one namespace per field and sprout.
//!
//! A secret lives only in the keychain, never in a file or a log, and not in an error either.
//! Each sprout declares the names it may use; the broker checks the name. The names a sprout
//! has set are kept in one more keychain entry, so removing a sprout (or a field) can delete
//! them all.

use std::collections::BTreeSet;
use std::sync::Arc;

use serde_json::{Value, json};

use super::{Api, CallError, Origin, fail, invalid, text};
use crate::broker::Request;

const SERVICE: &str = "dev.srctool.croft";
const LONGEST_NAME: usize = 128;

/// Where secrets are kept. The OS keychain in the app, memory in tests.
pub trait Vault: Send + Sync + 'static {
    /// # Errors
    ///
    /// When the store can't be reached; the message never holds a value.
    fn get(&self, account: &str) -> Result<Option<String>, StoreError>;

    /// # Errors
    ///
    /// When the store can't be reached or refuses.
    fn set(&self, account: &str, value: &str) -> Result<(), StoreError>;

    /// Removes an entry; one that isn't there is not an error.
    ///
    /// # Errors
    ///
    /// When the store can't be reached or refuses.
    fn delete(&self, account: &str) -> Result<(), StoreError>;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the keychain is not available")]
pub struct StoreError;

/// The OS keychain: Keychain Services, Credential Manager, or the Secret Service.
pub struct Keychain;

impl Keychain {
    fn entry(account: &str) -> Result<keyring::Entry, StoreError> {
        keyring::Entry::new(SERVICE, account).map_err(|_| StoreError)
    }
}

impl Vault for Keychain {
    fn get(&self, account: &str) -> Result<Option<String>, StoreError> {
        match Self::entry(account)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(StoreError),
        }
    }

    fn set(&self, account: &str, value: &str) -> Result<(), StoreError> {
        Self::entry(account)?
            .set_password(value)
            .map_err(|_| StoreError)
    }

    fn delete(&self, account: &str) -> Result<(), StoreError> {
        match Self::entry(account)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(StoreError),
        }
    }
}

/// A secret's account in the keychain; the field and the sprout keep two sprouts apart.
fn account(field: &str, sprout: &str, name: &str) -> String {
    format!("{field}/{sprout}/{name}")
}

/// The entry that lists a sprout's names. Names can't contain `/`, so none collides with it.
fn index(field: &str, sprout: &str) -> String {
    format!("{field}/{sprout}/")
}

fn unavailable(_: StoreError) -> CallError {
    fail(
        -32004,
        "croft-secrets-call-unavailable",
        "The system keychain isn't available.",
    )
}

fn name_of(params: &Value) -> Result<&str, CallError> {
    let name = text(params, "name")?;
    if name.len() > LONGEST_NAME || name.contains('/') || name.chars().any(char::is_control) {
        return Err(invalid(
            "croft-secrets-call-invalid",
            "A secret's name is plain text without `/`.",
        ));
    }
    Ok(name)
}

impl Api {
    /// Replaces where secrets are kept.
    pub fn set_vault(&self, store: Arc<dyn Vault>) {
        *self
            .vault
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = store;
    }

    fn store(&self) -> Arc<dyn Vault> {
        self.vault
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub(super) fn secrets(
        &self,
        origin: &Origin<'_>,
        permissions: &[Value],
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let name = name_of(params)?;
        self.allow(origin, permissions, &Request::Secret(name.to_owned()))?;
        let store = self.store();
        let key = account(origin.field, origin.sprout, name);
        let names = index(origin.field, origin.sprout);
        match method {
            "secrets.get" => Ok(json!({ "value": store.get(&key).map_err(unavailable)? })),
            "secrets.set" => {
                let value = params
                    .get("value")
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid("croft-secrets-call-invalid", "`value` is missing."))?;
                // The list first: a name nobody can find would never be cleaned up.
                let mut listed = read_names(&*store, &names)?;
                if listed.insert(name.to_owned()) {
                    write_names(&*store, &names, &listed)?;
                }
                store.set(&key, value).map_err(unavailable)?;
                Ok(Value::Null)
            }
            "secrets.delete" => {
                store.delete(&key).map_err(unavailable)?;
                let mut listed = read_names(&*store, &names)?;
                if listed.remove(name) {
                    write_names(&*store, &names, &listed)?;
                }
                Ok(Value::Null)
            }
            _ => Err(super::not_served(method)),
        }
    }

    /// Deletes every secret of a sprout in a field: when the sprout is uninstalled or the field
    /// is deleted. Returns how many could not be removed.
    pub fn delete_secrets(&self, field: &str, sprout: &str) -> usize {
        let store = self.store();
        let names = index(field, sprout);
        let listed = read_names(&*store, &names).unwrap_or_default();
        let mut failed = 0;
        for name in &listed {
            if store.delete(&account(field, sprout, name)).is_err() {
                failed += 1;
            }
        }
        if failed == 0 && store.delete(&names).is_err() {
            failed += 1;
        }
        failed
    }
}

fn read_names(store: &dyn Vault, key: &str) -> Result<BTreeSet<String>, CallError> {
    Ok(store
        .get(key)
        .map_err(unavailable)?
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default())
}

fn write_names(store: &dyn Vault, key: &str, names: &BTreeSet<String>) -> Result<(), CallError> {
    if names.is_empty() {
        return store.delete(key).map_err(unavailable);
    }
    store
        .set(key, &serde_json::to_string(names).unwrap_or_default())
        .map_err(unavailable)
}

/// A store in memory, for tests and for a machine with no keychain.
#[derive(Default)]
pub struct MemoryVault(std::sync::Mutex<std::collections::BTreeMap<String, String>>);

impl MemoryVault {
    /// The accounts held, for a test that checks nothing is left behind.
    #[must_use]
    pub fn accounts(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .keys()
            .cloned()
            .collect()
    }
}

impl Vault for MemoryVault {
    fn get(&self, account: &str) -> Result<Option<String>, StoreError> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(account)
            .cloned())
    }

    fn set(&self, account: &str, value: &str) -> Result<(), StoreError> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(account.to_owned(), value.to_owned());
        Ok(())
    }

    fn delete(&self, account: &str) -> Result<(), StoreError> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(account);
        Ok(())
    }
}

/// Uninstalling a sprout removes its secrets with it (the hook `Sprouts::uninstall` calls).
impl crate::sprouts::SecretStore for Api {
    fn forget(&self, field: &str, sprout: &str) -> std::io::Result<()> {
        match self.delete_secrets(field, sprout) {
            0 => Ok(()),
            left => Err(std::io::Error::other(format!(
                "{left} secrets could not be removed from the keychain"
            ))),
        }
    }
}
