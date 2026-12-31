//! Update check. A small `update.json` on any web host says what the newest version is. It must be
//! signed with the release key, so whoever runs the host can't slip in a different program.
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use ring::signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Manifest {
    pub version: String,
    /// Address of the zip.
    pub url: String,
    pub sha256: String,
    #[serde(default)]
    pub notes: String,
    pub sig: String,
}

impl Manifest {
    fn signed_part(&self) -> String {
        format!("orbyte-update\n{}\n{}\n{}\n{}", self.version, self.url, self.sha256, self.notes)
    }
    pub fn check(&self, public: &str) -> Result<(), String> {
        let k = B64.decode(public).map_err(|_| "The update key in this build is damaged")?;
        let s = B64.decode(&self.sig).map_err(|_| "The update isn't signed")?;
        UnparsedPublicKey::new(&ED25519, k).verify(self.signed_part().as_bytes(), &s).map_err(|_| "The update isn't signed by Orbyte's release key, so it was ignored".to_string())?;
        if self.url.starts_with("https://") { Ok(()) } else { Err("The update address isn't secure".into()) }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
pub fn sha256(d: &[u8]) -> String {
    hex(ring::digest::digest(&ring::digest::SHA256, d).as_ref())
}
/// (secret, public), both as text.
pub fn new_key() -> Result<(String, String), String> {
    let k = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).map_err(|e| e.to_string())?;
    let p = Ed25519KeyPair::from_pkcs8(k.as_ref()).map_err(|e| e.to_string())?;
    Ok((B64.encode(k.as_ref()), B64.encode(p.public_key().as_ref())))
}
/// The public half of a saved release key.
pub fn public_key(secret: &str) -> Result<String, String> {
    let k = B64.decode(secret.trim()).map_err(|_| "update-key.txt isn't a release key")?;
    Ok(B64.encode(Ed25519KeyPair::from_pkcs8(&k).map_err(|e| e.to_string())?.public_key().as_ref()))
}
pub fn sign(m: &mut Manifest, secret: &str) -> Result<(), String> {
    let k = B64.decode(secret.trim()).map_err(|_| "That isn't a release key")?;
    let k = Ed25519KeyPair::from_pkcs8(&k).map_err(|e| e.to_string())?;
    m.sig = B64.encode(k.sign(m.signed_part().as_bytes()).as_ref());
    Ok(())
}
/// What a published list of file fingerprints is signed for. Update files start differently, so one signature can't stand in for the other.
pub const LIST: &str = "orbyte";
fn field(b: &[u8]) -> Vec<u8> {
    [&(b.len() as u32).to_be_bytes(), b].concat()
}
/// The release key as OpenSSH writes it, in the form `ssh-keygen -Y verify` reads.
pub fn signer(public: &str) -> Result<String, String> {
    let k = B64.decode(public).map_err(|_| "That isn't a release key")?;
    Ok(format!("orbyte ssh-ed25519 {}\n", B64.encode([field(b"ssh-ed25519"), field(&k)].concat())))
}
/// An OpenSSH signature of `text`, which Windows, macOS and Linux can check without installing anything.
pub fn sign_list(text: &[u8], secret: &str) -> Result<String, String> {
    let k = B64.decode(secret.trim()).map_err(|_| "That isn't a release key")?;
    let k = Ed25519KeyPair::from_pkcs8(&k).map_err(|e| e.to_string())?;
    let about = [field(LIST.as_bytes()), field(b""), field(b"sha512")].concat();
    let sum = ring::digest::digest(&ring::digest::SHA512, text);
    let sig = k.sign(&[b"SSHSIG".as_slice(), &about, &field(sum.as_ref())].concat());
    let public = [field(b"ssh-ed25519"), field(k.public_key().as_ref())].concat();
    let sig = [field(b"ssh-ed25519"), field(sig.as_ref())].concat();
    let all = B64.encode([b"SSHSIG".as_slice(), &1u32.to_be_bytes(), &field(&public), &about, &field(&sig)].concat());
    let lines = all.as_bytes().chunks(70).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("\n");
    Ok(format!("-----BEGIN SSH SIGNATURE-----\n{lines}\n-----END SSH SIGNATURE-----\n"))
}
/// Is `a` a higher version than `b`?
pub fn newer(a: &str, b: &str) -> bool {
    let n = |s: &str| s.trim_start_matches('v').split('.').map(|p| p.parse::<u32>().unwrap_or(0)).chain([0, 0, 0]).take(3).collect::<Vec<_>>();
    n(a) > n(b)
}

/// The newest version, if it's newer than `current`.
pub async fn look(http: &reqwest::Client, url: &str, public: &str, current: &str) -> Result<Option<Manifest>, String> {
    let r = http.get(url).timeout(std::time::Duration::from_secs(20)).send().await.map_err(|_| "Couldn't reach the update page. Check your internet and try again.")?;
    if r.status() == 404 {
        return Err("No version has been published yet".into());
    }
    if !r.status().is_success() {
        return Err(format!("Couldn't check for updates ({})", r.status()));
    }
    let m: Manifest = r.json().await.map_err(|_| "The update file is damaged")?;
    m.check(public)?;
    Ok(newer(&m.version, current).then_some(m))
}
pub async fn download(http: &reqwest::Client, m: &Manifest) -> Result<Vec<u8>, String> {
    let r = http.get(&m.url).send().await.map_err(|e| format!("Couldn't download the update: {}", e.without_url()))?;
    if !r.status().is_success() {
        return Err(format!("Couldn't download the update ({})", r.status()));
    }
    let d = r.bytes().await.map_err(|_| "The download stopped early. Try again.")?;
    if sha256(&d) == m.sha256.to_lowercase() { Ok(d.to_vec()) } else { Err("The download was damaged. Try again.".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_trusts_the_release_key() {
        let ((secret, public), (_, other)) = (new_key().unwrap(), new_key().unwrap());
        let mut m = Manifest { version: "0.5.0".into(), url: "https://example.com/o.zip".into(), sha256: sha256(b"zip"), ..Default::default() };
        assert!(m.check(&public).is_err());
        assert_eq!(public_key(&secret).unwrap(), public);
        sign(&mut m, &secret).unwrap();
        assert!(m.check(&public).is_ok() && m.check(&other).is_err());
        m.url = "https://evil.example/o.zip".into();
        assert!(m.check(&public).is_err());
        assert!(newer("0.10.0", "0.9.9") && newer("v1", "0.9") && !newer("0.4.0", "0.4.0"));
    }
    #[test]
    fn a_signed_list_is_laid_out_as_openssh_expects() {
        let (secret, public) = new_key().unwrap();
        let text = sign_list(b"abc  Orbyte-setup.exe\n", &secret).unwrap();
        let body: String = text.lines().filter(|l| !l.starts_with('-')).collect();
        let b = B64.decode(body).unwrap();
        assert!(b.starts_with(b"SSHSIG\0\0\0\x01") && text.lines().all(|l| l.len() <= 70));
        let sum = ring::digest::digest(&ring::digest::SHA512, b"abc  Orbyte-setup.exe\n");
        let said = [b"SSHSIG".as_slice(), &field(b"orbyte"), &field(b""), &field(b"sha512"), &field(sum.as_ref())].concat();
        UnparsedPublicKey::new(&ED25519, B64.decode(&public).unwrap()).verify(&said, &b[b.len() - 64..]).unwrap();
        assert!(signer(&public).unwrap().starts_with("orbyte ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI"));
        assert!(sign_list(b"x", "nonsense").is_err());
    }
}
