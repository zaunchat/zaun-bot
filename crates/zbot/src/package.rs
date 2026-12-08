//! The `.zbot` container and its signed header (specification §4.9).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use sha3::{Digest, Sha3_256};

use crate::manifest::{self, Manifest};

pub const MAGIC: &[u8; 4] = b"ZBOT";
pub const PUBLIC_KEY_LEN: usize = 1985;
pub const SIGNATURE_LEN: usize = 3374;
pub const WORLD: &str = "zaun:bot/bot@0.4.0";
const MAX_COMPONENT: usize = 64 << 20;

/// A decoded package.
pub struct Package {
    pub header: Vec<u8>,
    pub signature: Vec<u8>,
    pub manifest: Vec<u8>,
    pub component: Vec<u8>,
}

pub fn sha3(bytes: &[u8]) -> [u8; 32] {
    Sha3_256::digest(bytes).into()
}

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), String> {
    let len = u32::try_from(bytes.len()).map_err(|_| "field too large".to_owned())?;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

/// The canonical `BotPackage` header bytes (fields 1–9).
fn header(m: &Manifest, key: &[u8], manifest: &[u8], component: &[u8]) -> Result<Vec<u8>, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?;
    let created_at = u64::try_from(now.as_millis()).map_err(|e| e.to_string())?;
    let mut h = vec![0x01];
    put_bytes(&mut h, b"zaun-bot/v1")?;
    put_bytes(&mut h, m.app_id.as_bytes())?;
    put_bytes(&mut h, m.version.as_bytes())?;
    h.extend_from_slice(key);
    put_bytes(&mut h, WORLD.as_bytes())?;
    h.extend_from_slice(&sha3(manifest));
    h.extend_from_slice(&sha3(component));
    h.extend_from_slice(&created_at.to_be_bytes());
    Ok(h)
}

/// `zbot pack`.
pub fn pack(
    dir: &Path,
    component: Option<PathBuf>,
    out: Option<PathBuf>,
    unsigned: bool,
    key: Option<PathBuf>,
) -> Result<(), String> {
    if !unsigned {
        let _ = key;
        return Err(
            "signed packages need `zbot sign`, which is not built yet; pass --unsigned \
                    for a development package"
                .to_owned(),
        );
    }
    let m = manifest::load(dir)?;
    let component = match component {
        Some(path) => path,
        None => crate::build_cmd::output(dir)?,
    };
    let out = out.unwrap_or_else(|| PathBuf::from(format!("{}-{}.zbot", m.app_id, m.version)));
    let size = write_unsigned(&m, &component, &out)?;
    println!("wrote {} (unsigned, {} KiB)", out.display(), size / 1024);
    Ok(())
}

/// Writes the unsigned package of manifest `m` and the component at `component` to `out`;
/// the component's size.
pub fn write_unsigned(m: &Manifest, component: &Path, out: &Path) -> Result<usize, String> {
    let wasm = std::fs::read(component).map_err(|e| format!("{}: {e}", component.display()))?;
    if wasm.len() > MAX_COMPONENT {
        return Err("the component is larger than 64 MiB".to_owned());
    }
    let json = serde_json::to_vec(m).map_err(|e| e.to_string())?;
    let mut file = MAGIC.to_vec();
    file.push(0x01);
    put_bytes(&mut file, &header(m, &[0; PUBLIC_KEY_LEN], &json, &wasm)?)?;
    file.extend_from_slice(&[0; SIGNATURE_LEN]);
    put_bytes(&mut file, &json)?;
    put_bytes(&mut file, &wasm)?;
    std::fs::write(out, file).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(wasm.len())
}

pub struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if n > self.0.len() {
            return Err("truncated package".to_owned());
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    pub fn bytes(&mut self, max: usize) -> Result<&'a [u8], String> {
        let len: [u8; 4] = self
            .take(4)?
            .try_into()
            .map_err(|_| "truncated".to_owned())?;
        let len = u32::from_be_bytes(len) as usize;
        if len > max {
            return Err("a package field exceeds its limit".to_owned());
        }
        self.take(len)
    }
}

/// Parses a `.zbot` file (structure only; hashes are checked by `inspect`).
pub fn read(file: &[u8]) -> Result<Package, String> {
    let mut r = Reader(file);
    if r.take(4)? != MAGIC || r.take(1)? != [0x01] {
        return Err("not a zaun-bot/v1 package".to_owned());
    }
    let header = r.bytes(4096)?.to_vec();
    let signature = r.take(SIGNATURE_LEN)?.to_vec();
    let manifest = r.bytes(65_536)?.to_vec();
    let component = r.bytes(MAX_COMPONENT)?.to_vec();
    if !r.0.is_empty() {
        return Err("trailing bytes after the component".to_owned());
    }
    Ok(Package {
        header,
        signature,
        manifest,
        component,
    })
}
