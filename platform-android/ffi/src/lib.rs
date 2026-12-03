use std::sync::{Arc, Mutex};

uniffi::setup_scaffolding!();

// the desktop core which is shared as it is. 
// the parts only the desktop uses stay unused here
#[path = "../../../src/backend.rs"]
#[allow(dead_code, unexpected_cfgs)]
mod backend;

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum VaultError {
    #[error("{reason}")]
    Failed { reason: String },
}

impl From<backend::Error> for VaultError {
    fn from(error: backend::Error) -> Self {
        Self::Failed {
            reason: error.to_string(),
        }
    }
}

// what the UI shows for one key. `expires` is unix milliseconds
#[derive(uniffi::Record)]
pub struct Entry {
    pub name: String,
    pub code: String,
    pub secret: String,
    pub valid: bool,
    pub expires: u64,
    pub period: u64,
}

#[derive(uniffi::Object)]
pub struct Vault {
    inner: Mutex<backend::Vault>,
}

#[uniffi::export]
impl Vault {
    #[uniffi::constructor]
    pub fn open(path: String) -> Result<Arc<Self>, VaultError> {
        let inner = backend::Vault::open(path)?;
        Ok(Arc::new(Self {
            inner: Mutex::new(inner),
        }))
    }

    pub fn entries(&self, unix: u64) -> Vec<Entry> {
        self.lock()
            .rows(unix)
            .into_iter()
            .map(|row| Entry {
                name: row.name.to_owned(),
                code: row.code,
                secret: row.secret.to_owned(),
                valid: row.valid,
                expires: row.expires,
                period: row.period,
            })
            .collect()
    }

    pub fn add(&self, name: String, key: String) -> Result<(), VaultError> {
        Ok(self.lock().add(&name, &key)?)
    }

    // a blank name falls back to the one in the URI. it returns the name used
    pub fn add_uri(&self, uri: String, name: String) -> Result<String, VaultError> {
        Ok(self.lock().add_uri(&uri, Some(&name))?)
    }

    pub fn remove(&self, name: String) -> Result<(), VaultError> {
        Ok(self.lock().remove(&name)?)
    }

    pub fn restore(&self, index: u32, name: String, secret: String) -> Result<(), VaultError> {
        Ok(self.lock().restore(index as usize, &name, &secret)?)
    }
}

impl Vault {
    fn lock(&self) -> std::sync::MutexGuard<'_, backend::Vault> {
        self.inner
            .lock()
            .expect("the vault lock is never poisoned by a panic here")
    }
}