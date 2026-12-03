use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use hmac::digest::KeyInit;
use hmac::{Hmac, Mac};
use indexmap::IndexMap;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use sha2::{Sha256, Sha512};

const DEFAULT_DIGITS: u32 = 6;
const DEFAULT_PERIOD: u64 = 30;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the key is not a valid base32 secret")]
    InvalidSecret,
    #[error("invalid key settings: {0}")]
    InvalidSettings(&'static str),
    #[error("invalid otpauth URI: {0}")]
    InvalidUri(String),
    #[error("the name can't be empty")]
    EmptyName,
    #[error("a key named \"{0}\" already exists")]
    Duplicate(String),
    #[error("no key named \"{0}\"")]
    NotFound(String),
    #[error("can't find a place to keep data on this system")]
    NoDataDir,
    #[error("{}: {source}", .path.display())]
    Io { path: PathBuf, source: io::Error },
    #[error("{0}")]
    Crypt(String),
    #[error("{}: {source}", .path.display())]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Algorithm {
    #[default]
    Sha1,
    Sha256,
    Sha512,
}

impl Algorithm {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Sha1 => "SHA1",
            Self::Sha256 => "SHA256",
            Self::Sha512 => "SHA512",
        }
    }
}

impl FromStr for Algorithm {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        match s.to_ascii_uppercase().as_str() {
            "SHA1" => Ok(Self::Sha1),
            "SHA256" => Ok(Self::Sha256),
            "SHA512" => Ok(Self::Sha512),
            other => Err(Error::InvalidUri(format!("unknown algorithm \"{other}\""))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Key {
    secret: Vec<u8>,
    algorithm: Algorithm,
    digits: u32,
    period: u64,
}

impl Key {
    fn new(secret: Vec<u8>, algorithm: Algorithm, digits: u32, period: u64) -> Result<Self, Error> {
        if secret.is_empty() {
            return Err(Error::InvalidSecret);
        }
        if !(1..=9).contains(&digits) {
            return Err(Error::InvalidSettings("digits must be 1 to 9"));
        }
        if period == 0 {
            return Err(Error::InvalidSettings("period must be above 0"));
        }
        Ok(Self {
            secret,
            algorithm,
            digits,
            period,
        })
    }

    // a bare base32 secret or a full otpauth:// URI
    fn parse(input: &str) -> Result<Self, Error> {
        let input = input.trim();
        if strip_scheme(input).is_some() {
            return Ok(Uri::parse(input)?.key);
        }
        let secret = base32_decode(input).ok_or(Error::InvalidSecret)?;
        Self::new(secret, Algorithm::Sha1, DEFAULT_DIGITS, DEFAULT_PERIOD)
    }

    fn code_at(&self, unix: u64) -> String {
        let code = self.hotp(unix / self.period);
        format!("{code:0width$}", width = self.digits as usize)
    }

    const fn remaining_at(&self, unix: u64) -> u64 {
        self.period - unix % self.period
    }

    // the bare secret when every setting is the default, so the vault stays readable
    fn to_stored(&self) -> String {
        let secret = base32_encode(&self.secret);
        if self.algorithm == Algorithm::Sha1
            && self.digits == DEFAULT_DIGITS
            && self.period == DEFAULT_PERIOD
        {
            return secret;
        }
        format!(
            "otpauth://totp/wauther?secret={secret}&algorithm={}&digits={}&period={}",
            self.algorithm.as_str(),
            self.digits,
            self.period,
        )
    }

    fn hotp(&self, counter: u64) -> u32 {
        let message = counter.to_be_bytes();
        let digest = match self.algorithm {
            Algorithm::Sha1 => hmac_bytes::<Hmac<Sha1>>(&self.secret, &message),
            Algorithm::Sha256 => hmac_bytes::<Hmac<Sha256>>(&self.secret, &message),
            Algorithm::Sha512 => hmac_bytes::<Hmac<Sha512>>(&self.secret, &message),
        };
        let offset = usize::from(digest[digest.len() - 1] & 0x0f);
        let word: [u8; 4] = digest[offset..offset + 4]
            .try_into()
            .expect("the offset is at most 15 and every digest is longer than 19 bytes");
        (u32::from_be_bytes(word) & 0x7fff_ffff) % 10_u32.pow(self.digits)
    }
}

fn hmac_bytes<M: Mac + KeyInit>(key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut mac = <M as KeyInit>::new_from_slice(key).expect("HMAC accepts keys of any length");
    mac.update(message);
    mac.finalize().into_bytes().to_vec()
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[derive(Debug, PartialEq, Eq)]
struct Uri {
    name: Option<String>,
    key: Key,
}

fn strip_scheme(input: &str) -> Option<&str> {
    let (scheme, rest) = input.split_at_checked(10)?;
    scheme.eq_ignore_ascii_case("otpauth://").then_some(rest)
}

impl Uri {
    // the name is the label, with the issuer in front if the label has no ":" of its own
    fn parse(uri: &str) -> Result<Self, Error> {
        let bad = |why: &str| Error::InvalidUri(why.to_owned());

        let rest =
            strip_scheme(uri.trim()).ok_or_else(|| bad("it doesn't start with otpauth://"))?;
        let (kind, rest) = rest.split_once('/').ok_or_else(|| bad("no label"))?;
        if !kind.eq_ignore_ascii_case("totp") {
            return Err(bad("only totp keys are supported"));
        }
        let (label, query) = rest.split_once('?').unwrap_or((rest, ""));
        let label = percent_decode(label).ok_or_else(|| bad("bad % escape in the label"))?;

        let (mut secret, mut issuer) = (None, None);
        let (mut algorithm, mut digits, mut period) =
            (Algorithm::Sha1, DEFAULT_DIGITS, DEFAULT_PERIOD);
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            let value = percent_decode(value).ok_or_else(|| bad("bad % escape"))?;
            match name.to_ascii_lowercase().as_str() {
                "secret" => secret = Some(value),
                "issuer" => issuer = Some(value),
                "algorithm" => algorithm = value.parse()?,
                "digits" => digits = value.parse().map_err(|_| bad("digits isn't a number"))?,
                "period" => period = value.parse().map_err(|_| bad("period isn't a number"))?,
                _ => {}
            }
        }

        let secret = secret.ok_or_else(|| bad("no secret"))?;
        let secret = base32_decode(&secret).ok_or(Error::InvalidSecret)?;
        let key = Key::new(secret, algorithm, digits, period)?;

        let trimmed = |text: String| Some(text.trim().to_owned()).filter(|text| !text.is_empty());
        let name = match (trimmed(label), issuer.and_then(trimmed)) {
            (Some(label), Some(issuer)) if !label.contains(':') => {
                Some(format!("{issuer}: {label}"))
            }
            (Some(label), _) => Some(label),
            (None, issuer) => issuer,
        };

        Ok(Self { name, key })
    }
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hex = input.get(i + 1..i + 3)?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

const BASE32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

// ignores case, whitespace, dashes and padding, as pasted secrets are often grouped
fn base32_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 5 / 8);
    let (mut buffer, mut bits) = (0_u32, 0_u32);
    for c in input
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '='))
    {
        let value = BASE32
            .iter()
            .position(|&b| char::from(b) == c.to_ascii_uppercase())?;
        buffer = (buffer << 5) | u32::try_from(value).ok()?;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from(buffer >> bits).ok()?);
            buffer &= (1 << bits) - 1;
        }
    }
    (!out.is_empty()).then_some(out)
}

fn base32_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 8 / 5 + 1);
    let (mut buffer, mut bits) = (0_u32, 0_u32);
    for &byte in data {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(char::from(BASE32[(buffer >> bits) as usize & 31]));
        }
        buffer &= (1 << bits) - 1;
    }
    if bits > 0 {
        out.push(char::from(BASE32[(buffer << (5 - bits)) as usize & 31]));
    }
    out
}

fn read_json<T: DeserializeOwned + Default>(path: &Path) -> Result<T, Error> {
    match fs::read_to_string(path) {
        Ok(text) if text.trim().is_empty() => Ok(T::default()),
        Ok(text) => serde_json::from_str(&text).map_err(|source| Error::Json {
            path: path.to_owned(),
            source,
        }),
        Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(source) => Err(Error::Io {
            path: path.to_owned(),
            source,
        }),
    }
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), Error> {
    let json = serde_json::to_string_pretty(value).map_err(|source| Error::Json {
        path: path.to_owned(),
        source,
    })?;
    write_private(path, json.as_bytes()).map_err(|source| Error::Io {
        path: path.to_owned(),
        source,
    })
}

// writes to a temp file first so a crash can't leave half a file; owner-only on unix
fn write_private(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let temporary = path.with_extension("tmp");

    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temporary)?;
    file.write_all(contents)?;
    file.sync_all()?;
    drop(file);

    fs::rename(&temporary, path)
}

type Entries = IndexMap<String, String>;

// file layout when encrypted:
//   MAGIC | version | flags | nonce (12 bytes) | ChaCha20-Poly1305 ciphertext
// the first three fields are authenticated as AAD, so editing them breaks decryption
const MAGIC: &[u8] = b"WAUTHER";
const VERSION: u8 = 1;
const FLAGS: u8 = 0;

#[cfg(feature = "encrypt")]
mod crypt {
    use chacha20poly1305::aead::{Aead, KeyInit, OsRng, Payload};
    use chacha20poly1305::{AeadCore, ChaCha20Poly1305, Key};
    use zeroize::Zeroizing;

    use super::{Error, FLAGS, MAGIC, VERSION};

    const HEADER: usize = MAGIC.len() + 2;
    const NONCE: usize = 12;

    fn fail(what: &str, error: impl std::fmt::Display) -> Error {
        Error::Crypt(format!("{what}: {error}"))
    }

    fn header() -> [u8; HEADER] {
        let mut out = [0; HEADER];
        out[..MAGIC.len()].copy_from_slice(MAGIC);
        out[MAGIC.len()] = VERSION;
        out[MAGIC.len() + 1] = FLAGS;
        out
    }

    // says what went wrong with the keyring, since the fix differs for each
    fn keyring_error(error: keyring::Error) -> Error {
        let hint = match &error {
            keyring::Error::NoStorageAccess(_) | keyring::Error::PlatformFailure(_) => {
                "is the keyring locked, or is no Secret Service running (gnome-keyring, kwallet)?"
            }
            _ => "the system keyring refused the request",
        };
        Error::Crypt(format!("{hint} ({error})"))
    }

    // where the key lives: the OS keyring, or plain memory under test, so unit tests never touch
    // the real keyring
    #[cfg(test)]
    use self::memory as store;
    #[cfg(not(test))]
    use self::os as store;

    // the key is a random 32 bytes held in the OS keyring, never next to the vault
    #[allow(dead_code)]
    pub mod os {
        use zeroize::Zeroizing;

        use super::{Error, keyring_error};

        fn entry() -> Result<keyring::Entry, Error> {
            keyring::Entry::new("wauther", "vault-key").map_err(keyring_error)
        }

        pub fn get() -> Result<Option<Zeroizing<Vec<u8>>>, Error> {
            match entry()?.get_secret() {
                Ok(bytes) => Ok(Some(Zeroizing::new(bytes))),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(e) => Err(keyring_error(e)),
            }
        }

        pub fn set(bytes: &[u8]) -> Result<(), Error> {
            entry()?.set_secret(bytes).map_err(keyring_error)
        }

        // only the ignored keyring test needs it
        #[cfg(test)]
        pub fn delete() -> Result<(), Error> {
            entry()?.delete_credential().map_err(keyring_error)
        }
    }

    #[cfg(test)]
    pub mod memory {
        use std::cell::RefCell;

        use zeroize::Zeroizing;

        use super::Error;

        // one slot per test thread, so tests don't see each other's key
        thread_local! {
            static SLOT: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
        }

        pub fn get() -> Result<Option<Zeroizing<Vec<u8>>>, Error> {
            Ok(SLOT.with(|s| s.borrow().clone()).map(Zeroizing::new))
        }

        pub fn set(bytes: &[u8]) -> Result<(), Error> {
            SLOT.with(|s| *s.borrow_mut() = Some(bytes.to_vec()));
            Ok(())
        }
    }

    fn key(create: bool) -> Result<Key, Error> {
        match store::get()? {
            Some(bytes) => <[u8; 32]>::try_from(bytes.as_slice())
                .map(Key::from)
                .map_err(|_| Error::Crypt("the keyring holds a malformed vault key".to_owned())),
            None if create => {
                let key = ChaCha20Poly1305::generate_key(&mut OsRng);
                store::set(&key)?;
                Ok(key)
            }
            None => Err(Error::Crypt(
                "this vault is encrypted but its key isn't in the system keyring. \
                 If you have a plain backup, use that"
                    .to_owned(),
            )),
        }
    }

    pub fn seal(plain: &[u8]) -> Result<Vec<u8>, Error> {
        let cipher = ChaCha20Poly1305::new(&key(true)?);
        let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
        let header = header();
        let sealed = cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: plain,
                    aad: &header,
                },
            )
            .map_err(|e| fail("can't encrypt the vault", e))?;
        let mut out = Vec::with_capacity(HEADER + NONCE + sealed.len());
        out.extend_from_slice(&header);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&sealed);
        Ok(out)
    }

    pub fn open(data: &[u8]) -> Result<Zeroizing<Vec<u8>>, Error> {
        if data.len() < HEADER + NONCE {
            return Err(Error::Crypt("the vault file is truncated".to_owned()));
        }
        let (header, rest) = data.split_at(HEADER);
        if header[MAGIC.len()] != VERSION || header[MAGIC.len() + 1] != FLAGS {
            return Err(Error::Crypt(
                "this vault was made by a newer WAuther; update the app".to_owned(),
            ));
        }
        let (nonce, sealed) = rest.split_at(NONCE);
        ChaCha20Poly1305::new(&key(false)?)
            .decrypt(
                nonce.into(),
                Payload {
                    msg: sealed,
                    aad: header,
                },
            )
            .map(Zeroizing::new)
            .map_err(|_| {
                Error::Crypt("can't decrypt the vault: wrong key or damaged file".to_owned())
            })
    }
}

#[cfg(not(feature = "encrypt"))]
mod crypt {
    use super::Error;

    fn unsupported() -> Error {
        Error::Crypt("encryption needs the desktop build".to_owned())
    }

    pub fn seal(_: &[u8]) -> Result<Vec<u8>, Error> {
        Err(unsupported())
    }

    pub fn open(_: &[u8]) -> Result<Vec<u8>, Error> {
        Err(unsupported())
    }
}

// the vault file: plain JSON, or encrypted when it starts with MAGIC
fn read_vault(path: &Path) -> Result<(Entries, bool), Error> {
    let data = match fs::read(path) {
        Ok(data) => data,
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            return Ok((Entries::new(), false));
        }
        Err(source) => {
            return Err(Error::Io {
                path: path.to_owned(),
                source,
            });
        }
    };
    // anything starting with MAGIC must decrypt; it is never retried as JSON
    let encrypted = data.starts_with(MAGIC);
    let plain;
    let text: &[u8] = if encrypted {
        plain = crypt::open(&data)?;
        &plain
    } else {
        &data
    };
    if text.iter().all(u8::is_ascii_whitespace) {
        return Ok((Entries::new(), encrypted));
    }
    let entries = serde_json::from_slice(text).map_err(|source| Error::Json {
        path: path.to_owned(),
        source,
    })?;
    Ok((entries, encrypted))
}

fn write_vault(path: &Path, entries: &Entries, encrypted: bool) -> Result<(), Error> {
    if !encrypted {
        return write_json(path, entries);
    }
    let json = serde_json::to_vec_pretty(entries).map_err(|source| Error::Json {
        path: path.to_owned(),
        source,
    })?;
    write_private(path, &crypt::seal(&json)?).map_err(|source| Error::Io {
        path: path.to_owned(),
        source,
    })
}

// what the UI shows for one key; `expires` is unix milliseconds
#[derive(Debug)]
pub struct Row<'a> {
    pub name: &'a str,
    pub code: String,
    pub secret: &'a str,
    pub valid: bool,
    pub expires: u64,
    pub period: u64,
}

// a JSON object of name -> key, in the order the keys were added
#[derive(Debug)]
pub struct Vault {
    path: PathBuf,
    entries: Entries,
    encrypted: bool,
}

impl Vault {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, Error> {
        let path = path.into();
        let (entries, encrypted) = read_vault(&path)?;
        Ok(Self {
            path,
            entries,
            encrypted,
        })
    }

    pub fn open_default() -> Result<Self, Error> {
        Self::open(Settings::load()?.vault_path()?)
    }

    #[cfg(test)]
    fn path(&self) -> &Path {
        &self.path
    }

    pub fn add(&mut self, name: &str, key: &str) -> Result<(), Error> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::EmptyName);
        }
        if self.entries.contains_key(name) {
            return Err(Error::Duplicate(name.to_owned()));
        }
        let stored = Key::parse(key)?.to_stored();
        self.change(|entries| {
            entries.insert(name.to_owned(), stored);
        })
    }

    // a blank `name` falls back to the one in the URI; returns the name used
    pub fn add_uri(&mut self, uri: &str, name: Option<&str>) -> Result<String, Error> {
        let parsed = Uri::parse(uri)?;
        let name = name
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .or(parsed.name)
            .ok_or(Error::EmptyName)?;
        self.add(&name, &parsed.key.to_stored())?;
        Ok(name)
    }

    // puts a removed key back where it was; the secret is stored as it was read
    pub fn restore(&mut self, index: usize, name: &str, secret: &str) -> Result<(), Error> {
        if self.entries.contains_key(name) {
            return Err(Error::Duplicate(name.to_owned()));
        }
        self.change(|entries| {
            entries.shift_insert(index.min(entries.len()), name.to_owned(), secret.to_owned());
        })
    }

    pub fn remove(&mut self, name: &str) -> Result<(), Error> {
        if !self.entries.contains_key(name) {
            return Err(Error::NotFound(name.to_owned()));
        }
        self.change(|entries| {
            entries.shift_remove(name);
        })
    }

    pub fn rows(&self, unix: u64) -> Vec<Row<'_>> {
        self.entries
            .iter()
            .map(|(name, secret)| match Key::parse(secret) {
                Ok(key) => Row {
                    name,
                    code: key.code_at(unix),
                    secret,
                    valid: true,
                    expires: (unix + key.remaining_at(unix)) * 1000,
                    period: key.period,
                },
                // an unreadable key gets a far expiry, or the UI would ask for new codes nonstop
                Err(_) => Row {
                    name,
                    code: String::new(),
                    secret,
                    valid: false,
                    expires: (unix + DEFAULT_PERIOD) * 1000,
                    period: DEFAULT_PERIOD,
                },
            })
            .collect()
    }

    // saves first, so a failed write leaves the vault as it was
    fn change(&mut self, edit: impl FnOnce(&mut Entries)) -> Result<(), Error> {
        let mut entries = self.entries.clone();
        edit(&mut entries);
        write_vault(&self.path, &entries, self.encrypted)?;
        self.entries = entries;
        Ok(())
    }

    pub fn is_encrypted(&self) -> bool {
        self.encrypted
    }

    // the key is created in the system keyring on first use
    pub fn encrypt(&mut self) -> Result<(), Error> {
        self.set_encrypted(true)
    }

    pub fn decrypt(&mut self) -> Result<(), Error> {
        self.set_encrypted(false)
    }

    fn set_encrypted(&mut self, encrypted: bool) -> Result<(), Error> {
        write_vault(&self.path, &self.entries, encrypted)?;
        self.encrypted = encrypted;
        Ok(())
    }
}

// ~/.wauther, where ~ is the user's home on every OS
fn home() -> Result<PathBuf, Error> {
    dirs::home_dir()
        .map(|dir| dir.join(".wauther"))
        .ok_or(Error::NoDataDir)
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    path: Option<PathBuf>,
}

impl Settings {
    pub fn file() -> Result<PathBuf, Error> {
        home().map(|dir| dir.join("config.json"))
    }

    pub fn load() -> Result<Self, Error> {
        Self::load_from(&Self::file()?)
    }

    pub fn load_from(file: &Path) -> Result<Self, Error> {
        read_json(file)
    }

    pub fn vault_path(&self) -> Result<PathBuf, Error> {
        match &self.path {
            Some(path) => Ok(path.clone()),
            None => home().map(|dir| dir.join("keys.json")),
        }
    }

    // the old vault file is left where it was
    pub fn set_vault_path(&mut self, path: &Path, file: &Path) -> Result<PathBuf, Error> {
        let path = std::path::absolute(path).map_err(|source| Error::Io {
            path: path.to_owned(),
            source,
        })?;
        self.path = Some(path.clone());
        write_json(file, self)?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA1_SECRET: &[u8] = b"12345678901234567890";
    const SHA256_SECRET: &[u8] = b"12345678901234567890123456789012";
    const SHA512_SECRET: &[u8] =
        b"1234567890123456789012345678901234567890123456789012345678901234";

    fn rfc_key(secret: &[u8], algorithm: Algorithm) -> Key {
        Key::new(secret.to_vec(), algorithm, 8, 30).expect("valid test key")
    }

    fn vault_in(dir: &tempfile::TempDir) -> Vault {
        Vault::open(dir.path().join("keys.json")).unwrap()
    }

    fn names(vault: &Vault) -> Vec<&str> {
        vault.entries.keys().map(String::as_str).collect()
    }

    #[test]
    fn sha1_matches_the_rfc_6238_vectors() {
        let key = rfc_key(SHA1_SECRET, Algorithm::Sha1);

        assert_eq!(key.code_at(59), "94287082");
        assert_eq!(key.code_at(1_111_111_109), "07081804");
        assert_eq!(key.code_at(1_111_111_111), "14050471");
        assert_eq!(key.code_at(1_234_567_890), "89005924");
        assert_eq!(key.code_at(2_000_000_000), "69279037");
        assert_eq!(key.code_at(20_000_000_000), "65353130");
    }

    #[test]
    fn sha256_matches_the_rfc_6238_vectors() {
        let key = rfc_key(SHA256_SECRET, Algorithm::Sha256);

        assert_eq!(key.code_at(59), "46119246");
        assert_eq!(key.code_at(1_111_111_109), "68084774");
    }

    #[test]
    fn sha512_matches_the_rfc_6238_vectors() {
        let key = rfc_key(SHA512_SECRET, Algorithm::Sha512);

        assert_eq!(key.code_at(59), "90693936");
        assert_eq!(key.code_at(1_111_111_109), "25091201");
    }

    #[test]
    fn a_code_is_the_same_for_the_whole_period() {
        let key = Key::parse("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap();

        assert_eq!(key.code_at(60), key.code_at(89));
        assert_ne!(key.code_at(89), key.code_at(90));
    }

    #[test]
    fn a_code_keeps_its_leading_zeros() {
        let key = rfc_key(SHA1_SECRET, Algorithm::Sha1);

        assert!(key.code_at(1_111_111_109).starts_with('0'));
    }

    #[test]
    fn the_default_key_makes_six_digits() {
        let key = Key::parse("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap();

        assert_eq!(key.code_at(59).len(), 6);
    }

    #[test]
    fn remaining_counts_down_from_the_period() {
        let key = Key::parse("GEZDGNBVGY3TQOJQ").unwrap();

        assert_eq!(key.remaining_at(60), 30);
        assert_eq!(key.remaining_at(89), 1);
    }

    #[test]
    fn a_key_ignores_case_spaces_dashes_and_padding() {
        let plain = Key::parse("GEZDGNBVGY3TQOJQ").unwrap();

        assert_eq!(Key::parse("gezd gnbv-gy3t qojq====").unwrap(), plain);
    }

    #[test]
    fn a_key_rejects_characters_outside_base32() {
        assert!(matches!(Key::parse("GEZDG1BV"), Err(Error::InvalidSecret)));
    }

    #[test]
    fn an_empty_key_is_rejected() {
        assert!(matches!(Key::parse("  "), Err(Error::InvalidSecret)));
    }

    #[test]
    fn digits_outside_one_to_nine_are_rejected() {
        let key = Key::new(vec![1], Algorithm::Sha1, 10, 30);

        assert!(matches!(key, Err(Error::InvalidSettings(_))));
    }

    #[test]
    fn a_zero_period_is_rejected() {
        let key = Key::new(vec![1], Algorithm::Sha1, 6, 0);

        assert!(matches!(key, Err(Error::InvalidSettings(_))));
    }

    #[test]
    fn a_default_key_is_stored_as_its_bare_secret() {
        let key = Key::parse("gezd gnbv gy3t qojq").unwrap();

        assert_eq!(key.to_stored(), "GEZDGNBVGY3TQOJQ");
    }

    #[test]
    fn a_custom_key_is_stored_as_a_uri_and_reads_back_the_same() {
        let key = Key::new(b"secret!".to_vec(), Algorithm::Sha256, 8, 60).unwrap();

        assert_eq!(Key::parse(&key.to_stored()).unwrap(), key);
    }

    #[test]
    fn base32_encodes_the_rfc_4648_vectors() {
        assert_eq!(base32_encode(b"f"), "MY");
        assert_eq!(base32_encode(b"fo"), "MZXQ");
        assert_eq!(base32_encode(b"foo"), "MZXW6");
        assert_eq!(base32_encode(b"foob"), "MZXW6YQ");
        assert_eq!(base32_encode(b"fooba"), "MZXW6YTB");
        assert_eq!(base32_encode(b"foobar"), "MZXW6YTBOI");
    }

    #[test]
    fn base32_decodes_the_rfc_4648_vectors() {
        assert_eq!(base32_decode("MY======").unwrap(), b"f");
        assert_eq!(base32_decode("MZXW6YQ=").unwrap(), b"foob");
        assert_eq!(base32_decode("MZXW6YTBOI======").unwrap(), b"foobar");
    }

    #[test]
    fn base32_round_trips_every_length() {
        for length in 1..=40_u8 {
            let data: Vec<u8> = (0..length).map(|i| i.wrapping_mul(37)).collect();

            assert_eq!(base32_decode(&base32_encode(&data)).unwrap(), data);
        }
    }

    #[test]
    fn a_uri_gives_its_secret_and_label() {
        let uri = Uri::parse("otpauth://totp/Alice?secret=GEZDGNBVGY3TQOJQ").unwrap();

        assert_eq!(uri.name.as_deref(), Some("Alice"));
        assert_eq!(uri.key, Key::parse("GEZDGNBVGY3TQOJQ").unwrap());
    }

    #[test]
    fn a_uri_label_is_percent_decoded() {
        let uri = Uri::parse("otpauth://totp/Example%3Aalice%40mail.com?secret=GEZDGNBV").unwrap();

        assert_eq!(uri.name.as_deref(), Some("Example:alice@mail.com"));
    }

    #[test]
    fn a_uri_issuer_is_put_before_a_label_without_one() {
        let uri = Uri::parse("otpauth://totp/alice?secret=GEZDGNBV&issuer=Example").unwrap();

        assert_eq!(uri.name.as_deref(), Some("Example: alice"));
    }

    #[test]
    fn a_uri_label_that_names_the_issuer_is_left_alone() {
        let uri =
            Uri::parse("otpauth://totp/Example:alice?secret=GEZDGNBV&issuer=Example").unwrap();

        assert_eq!(uri.name.as_deref(), Some("Example:alice"));
    }

    #[test]
    fn a_uri_without_a_label_is_named_after_its_issuer() {
        let uri = Uri::parse("otpauth://totp/?secret=GEZDGNBV&issuer=Example").unwrap();

        assert_eq!(uri.name.as_deref(), Some("Example"));
    }

    #[test]
    fn a_uri_can_set_algorithm_digits_and_period() {
        let uri =
            Uri::parse("otpauth://totp/a?secret=GEZDGNBV&algorithm=sha512&digits=8&period=60")
                .unwrap();

        assert_eq!(uri.key.algorithm, Algorithm::Sha512);
        assert_eq!(uri.key.digits, 8);
        assert_eq!(uri.key.period, 60);
    }

    #[test]
    fn a_uri_scheme_is_matched_in_any_case() {
        assert!(Uri::parse("OTPAUTH://TOTP/a?secret=GEZDGNBV").is_ok());
    }

    #[test]
    fn a_hotp_uri_is_rejected() {
        let uri = Uri::parse("otpauth://hotp/a?secret=GEZDGNBV&counter=1");

        assert!(matches!(uri, Err(Error::InvalidUri(_))));
    }

    #[test]
    fn a_uri_without_a_secret_is_rejected() {
        assert!(matches!(
            Uri::parse("otpauth://totp/a?issuer=x"),
            Err(Error::InvalidUri(_))
        ));
    }

    #[test]
    fn a_uri_with_an_unknown_algorithm_is_rejected() {
        let uri = Uri::parse("otpauth://totp/a?secret=GEZDGNBV&algorithm=MD5");

        assert!(matches!(uri, Err(Error::InvalidUri(_))));
    }

    #[test]
    fn something_that_is_not_a_uri_is_rejected() {
        assert!(matches!(
            Uri::parse("https://example.com"),
            Err(Error::InvalidUri(_))
        ));
        assert!(matches!(Uri::parse("é"), Err(Error::InvalidUri(_))));
    }

    #[test]
    fn percent_decoding_rejects_a_broken_escape() {
        assert_eq!(percent_decode("a%2"), None);
        assert_eq!(percent_decode("a%zz"), None);
    }

    #[test]
    fn percent_decoding_turns_plus_into_a_space() {
        assert_eq!(percent_decode("a+b%21").as_deref(), Some("a b!"));
    }

    #[test]
    fn a_missing_vault_file_is_an_empty_vault() {
        let dir = tempfile::tempdir().unwrap();

        assert!(vault_in(&dir).entries.is_empty());
    }

    #[test]
    fn an_added_key_is_still_there_after_reopening() {
        let dir = tempfile::tempdir().unwrap();
        vault_in(&dir).add("github", "GEZDGNBV").unwrap();

        assert_eq!(names(&vault_in(&dir)), ["github"]);
    }

    #[test]
    fn the_vault_file_is_a_plain_json_object_of_names_to_keys() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);
        vault.add("github", "gezd gnbv").unwrap();

        let text = fs::read_to_string(vault.path()).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();

        assert_eq!(json["github"], "GEZDGNBV");
    }

    #[test]
    fn keys_stay_in_the_order_they_were_added() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);
        for name in ["zed", "alpha", "mid"] {
            vault.add(name, "GEZDGNBV").unwrap();
        }

        assert_eq!(names(&vault_in(&dir)), ["zed", "alpha", "mid"]);
    }

    #[test]
    fn adding_a_name_twice_is_an_error_and_keeps_the_first_key() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);
        vault.add("a", "GEZDGNBV").unwrap();

        let result = vault.add("a", "MZXW6YTB");

        assert!(matches!(result, Err(Error::Duplicate(_))));
        assert_eq!(vault.entries["a"], "GEZDGNBV");
    }

    #[test]
    fn a_blank_name_is_rejected() {
        let dir = tempfile::tempdir().unwrap();

        assert!(matches!(
            vault_in(&dir).add("   ", "GEZDGNBV"),
            Err(Error::EmptyName)
        ));
    }

    #[test]
    fn a_bad_key_is_rejected_and_nothing_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);

        assert!(vault.add("a", "not base32!").is_err());
        assert!(vault.entries.is_empty());
        assert!(!vault.path().exists());
    }

    #[test]
    fn a_name_is_trimmed() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);
        vault.add("  github  ", "GEZDGNBV").unwrap();

        assert_eq!(names(&vault), ["github"]);
    }

    #[test]
    fn a_removed_key_is_gone_after_reopening() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);
        vault.add("a", "GEZDGNBV").unwrap();
        vault.add("b", "GEZDGNBV").unwrap();
        vault.remove("a").unwrap();

        assert_eq!(names(&vault_in(&dir)), ["b"]);
    }

    #[test]
    fn removing_a_missing_key_is_an_error() {
        let dir = tempfile::tempdir().unwrap();

        assert!(matches!(
            vault_in(&dir).remove("nope"),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn a_failed_save_leaves_the_vault_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        // a directory where the file should go makes the final rename fail
        let blocked = dir.path().join("keys.json");
        fs::create_dir(&blocked).unwrap();
        let mut vault = Vault {
            path: blocked,
            entries: Entries::new(),
            encrypted: false,
        };

        assert!(vault.add("a", "GEZDGNBV").is_err());
        assert!(vault.entries.is_empty());
    }

    #[test]
    fn add_uri_names_the_key_after_the_uri_label() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);

        let name = vault
            .add_uri("otpauth://totp/Example:alice?secret=GEZDGNBV", None)
            .unwrap();

        assert_eq!(name, "Example:alice");
        assert_eq!(names(&vault), ["Example:alice"]);
    }

    #[test]
    fn add_uri_prefers_the_name_it_is_given() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);

        let name = vault
            .add_uri("otpauth://totp/Example:alice?secret=GEZDGNBV", Some("mine"))
            .unwrap();

        assert_eq!(name, "mine");
    }

    #[test]
    fn add_uri_treats_a_blank_name_as_none() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);

        let name = vault
            .add_uri("otpauth://totp/Example:alice?secret=GEZDGNBV", Some("  "))
            .unwrap();

        assert_eq!(name, "Example:alice");
    }

    #[test]
    fn add_uri_needs_a_name_from_somewhere() {
        let dir = tempfile::tempdir().unwrap();

        let result = vault_in(&dir).add_uri("otpauth://totp/?secret=GEZDGNBV", None);

        assert!(matches!(result, Err(Error::EmptyName)));
    }

    #[test]
    fn add_uri_keeps_non_default_settings() {
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);
        vault
            .add_uri("otpauth://totp/a?secret=GEZDGNBV&digits=8&period=60", None)
            .unwrap();

        let key = Key::parse(&vault.entries["a"]).unwrap();

        assert_eq!((key.digits, key.period), (8, 60));
    }

    #[test]
    fn a_hand_edited_bad_key_is_a_row_without_a_code() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        fs::write(&path, r#"{"broken": "!!!"}"#).unwrap();
        let vault = Vault::open(&path).unwrap();

        let rows = vault.rows(100);

        assert!(!rows[0].valid);
        assert_eq!(rows[0].code, "");
        assert!(rows[0].expires > 100_000);
    }

    #[test]
    fn a_file_that_is_not_json_is_an_error_and_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        fs::write(&path, "not json").unwrap();

        assert!(matches!(Vault::open(&path), Err(Error::Json { .. })));
        assert_eq!(fs::read_to_string(&path).unwrap(), "not json");
    }

    #[test]
    fn an_empty_file_is_an_empty_vault() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        fs::write(&path, "").unwrap();

        assert!(Vault::open(&path).unwrap().entries.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn the_vault_file_can_only_be_read_by_its_owner() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let mut vault = vault_in(&dir);
        vault.add("a", "GEZDGNBV").unwrap();

        let mode = fs::metadata(vault.path()).unwrap().permissions().mode();

        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn missing_settings_are_the_defaults() {
        let dir = tempfile::tempdir().unwrap();

        let settings = Settings::load_from(&dir.path().join("config.json")).unwrap();

        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn a_chosen_vault_path_survives_reloading() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.json");
        let vault = dir.path().join("elsewhere.json");

        Settings::default().set_vault_path(&vault, &file).unwrap();
        let reloaded = Settings::load_from(&file).unwrap();

        assert_eq!(reloaded.vault_path().unwrap(), vault);
    }

    #[test]
    fn a_relative_vault_path_is_saved_as_an_absolute_one() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.json");

        let saved = Settings::default()
            .set_vault_path(Path::new("keys.json"), &file)
            .unwrap();

        assert!(saved.is_absolute());
    }
}

// the encrypted format; the key comes from `crypt::memory`, so none of this touches the real keyring
#[cfg(all(test, feature = "encrypt"))]
mod encrypted_tests {
    use super::*;

    const HEADER: usize = MAGIC.len() + 2;
    const BODY: usize = HEADER + 12;

    fn sample() -> Vec<u8> {
        br#"{"GitHub":"JBSWY3DPEHPK3PXP"}"#.to_vec()
    }

    fn flipped(data: &[u8], at: usize) -> Vec<u8> {
        let mut out = data.to_vec();
        out[at] ^= 1;
        out
    }

    #[test]
    fn sealed_data_opens_again() {
        let data = crypt::seal(&sample()).unwrap();

        assert!(data.starts_with(MAGIC));
        assert_eq!(crypt::open(&data).unwrap().as_slice(), sample().as_slice());
    }

    #[test]
    fn sealing_twice_gives_different_bytes() {
        assert_ne!(
            crypt::seal(&sample()).unwrap(),
            crypt::seal(&sample()).unwrap()
        );
    }

    #[test]
    fn the_header_is_authenticated() {
        let data = crypt::seal(&sample()).unwrap();

        // version and flags
        assert!(crypt::open(&flipped(&data, MAGIC.len())).is_err());
        assert!(crypt::open(&flipped(&data, MAGIC.len() + 1)).is_err());
    }

    #[test]
    fn a_changed_nonce_or_ciphertext_is_refused() {
        let data = crypt::seal(&sample()).unwrap();

        assert!(crypt::open(&flipped(&data, HEADER)).is_err());
        assert!(crypt::open(&flipped(&data, BODY)).is_err());
        assert!(crypt::open(&flipped(&data, data.len() - 1)).is_err());
    }

    #[test]
    fn a_short_file_is_refused() {
        let data = crypt::seal(&sample()).unwrap();

        assert!(crypt::open(&data[..MAGIC.len()]).is_err());
        assert!(crypt::open(&data[..BODY - 1]).is_err());
    }

    #[test]
    fn another_key_cannot_open_it() {
        let data = crypt::seal(&sample()).unwrap();
        crypt::memory::set(&[7; 32]).unwrap();

        assert!(crypt::open(&data).is_err());
    }

    #[test]
    fn a_vault_without_its_key_says_so() {
        let data = crypt::seal(&sample()).unwrap();
        // a fresh thread-local slot has no key
        let message = std::thread::spawn(move || crypt::open(&data).unwrap_err().to_string())
            .join()
            .unwrap();

        assert!(message.contains("key"));
    }

    #[test]
    fn a_malformed_key_is_refused() {
        crypt::memory::set(&[1; 5]).unwrap();

        assert!(crypt::seal(&sample()).is_err());
    }

    #[test]
    fn an_encrypted_file_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        let mut entries = Entries::new();
        entries.insert("GitHub".to_owned(), "JBSWY3DPEHPK3PXP".to_owned());

        write_vault(&path, &entries, true).unwrap();
        let (read, encrypted) = read_vault(&path).unwrap();

        assert!(encrypted);
        assert_eq!(read, entries);
    }

    #[test]
    fn an_encrypted_file_hides_its_names_and_keys() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        let mut entries = Entries::new();
        entries.insert("GitHub".to_owned(), "JBSWY3DPEHPK3PXP".to_owned());

        write_vault(&path, &entries, true).unwrap();
        let bytes = fs::read(&path).unwrap();

        assert!(!bytes.windows(6).any(|w| w == b"GitHub"));
        assert!(!bytes.windows(16).any(|w| w == b"JBSWY3DPEHPK3PXP"));
    }

    #[test]
    fn a_plain_file_still_reads_as_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        let mut entries = Entries::new();
        entries.insert("GitHub".to_owned(), "JBSWY3DPEHPK3PXP".to_owned());

        write_vault(&path, &entries, false).unwrap();
        let (read, encrypted) = read_vault(&path).unwrap();

        assert!(!encrypted);
        assert_eq!(read, entries);
    }

    #[test]
    fn a_damaged_encrypted_file_is_never_read_as_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        fs::write(&path, [MAGIC, b"{\"a\":\"b\"}"].concat()).unwrap();

        assert!(matches!(read_vault(&path), Err(Error::Crypt(_))));
    }

    #[test]
    fn a_vault_can_be_encrypted_and_decrypted_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.json");
        let mut vault = Vault::open(&path).unwrap();
        vault.add("GitHub", "JBSWY3DPEHPK3PXP").unwrap();

        vault.encrypt().unwrap();
        assert!(vault.is_encrypted());
        assert!(fs::read(&path).unwrap().starts_with(MAGIC));

        // changes keep it encrypted
        vault.add("Google", "GEZDGNBVGY3TQOJQ").unwrap();
        let again = Vault::open(&path).unwrap();
        assert!(again.is_encrypted());
        assert_eq!(again.rows(0).len(), 2);

        vault.decrypt().unwrap();
        assert!(!fs::read(&path).unwrap().starts_with(MAGIC));
        assert!(!Vault::open(&path).unwrap().is_encrypted());
    }

    // needs a real, unlocked keyring: `cargo test -- --ignored os_keyring`
    #[test]
    #[ignore]
    fn os_keyring_keeps_a_key() {
        crypt::os::set(&[9; 32]).unwrap();
        let got = crypt::os::get().unwrap().unwrap();
        crypt::os::delete().unwrap();

        assert_eq!(got.as_slice(), &[9; 32]);
        assert!(crypt::os::get().unwrap().is_none());
    }
}
