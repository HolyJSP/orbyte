//! For whoever publishes Orbyte. Used by `build.bat release`.
//!   release setup <owner/repo>     make the release key and release.cfg for a GitHub repository
//!   release key                    make a release key (keep update-key.txt secret)
//!   release manifest <zip> <url>   write dist/update.json for that zip
//!   release list <file>...        write dist/SHA256SUMS.txt for those files, signed
//!   release version                print this version
use orbyte_core::update::{Manifest, new_key, public_key, sha256, sign, sign_list, signer};
use std::{fs, path::Path};

fn key() -> Result<String, String> {
    let io = |e: std::io::Error| e.to_string();
    if fs::exists("update-key.txt").map_err(io)? {
        return public_key(&fs::read_to_string("update-key.txt").map_err(io)?);
    }
    let (secret, public) = new_key()?;
    fs::write("update-key.txt", secret).map_err(io)?;
    println!("Made update-key.txt. Keep it private and back it up: without it, installed copies can't update.");
    Ok(public)
}

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let io = |e: std::io::Error| e.to_string();
    match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["version"] => println!("{}", env!("CARGO_PKG_VERSION")),
        ["key"] => println!("Put this in release.cfg:\nORBYTE_UPDATE_KEY={}", key()?),
        ["setup", repo] => {
            let repo = repo.trim().trim_start_matches("https://github.com/").trim_end_matches('/').trim_end_matches(".git");
            let good = |s: &str| !s.is_empty() && !s.starts_with(['-', '.']) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
            if !repo.split_once('/').is_some_and(|(o, r)| good(o) && good(r)) {
                return Err("Type it as name/repository, like HolyJSP/orbyte".into());
            }
            if fs::exists("release.cfg").map_err(io)? {
                return Err("release.cfg already exists, so it wasn't changed".into());
            }
            let public = key()?;
            let at = format!("https://github.com/{repo}/releases");
            fs::write("release.cfg", format!("# Made by build.bat release\nORBYTE_REPO={repo}\nORBYTE_UPDATE_URL={at}/latest/download/update.json\nORBYTE_UPDATE_KEY={public}\nORBYTE_ZIP_URL={at}/download/v{{version}}/Orbyte-windows.zip\n# Your code signing command, without the file name. Leave empty until you have a certificate.\nSIGN_COMMAND=\n")).map_err(io)?;
            println!("Made release.cfg for github.com/{repo}");
        }
        ["manifest", zip, url] => {
            let secret = fs::read_to_string("update-key.txt").map_err(|_| "update-key.txt is missing. Run: build.bat key")?;
            let version = env!("CARGO_PKG_VERSION");
            let notes = fs::read_to_string("RELEASE-NOTES.txt").unwrap_or_default().replace('\r', "").trim().to_string();
            let mut m = Manifest { version: version.into(), url: url.replace("{version}", version), sha256: sha256(&fs::read(zip).map_err(io)?), notes, sig: String::new() };
            sign(&mut m, &secret)?;
            fs::write("dist/update.json", serde_json::to_string_pretty(&m).unwrap()).map_err(io)?;
            println!("Wrote dist/update.json for version {version}");
        }
        ["list", ref files @ ..] if !files.is_empty() => {
            let secret = fs::read_to_string("update-key.txt").map_err(|_| "update-key.txt is missing. Run: build.bat key")?;
            let mut list = String::new();
            for f in files {
                let name = Path::new(f).file_name().and_then(|n| n.to_str()).ok_or("That isn't a file")?;
                list += &format!("{}  {name}\n", sha256(&fs::read(f).map_err(|e| format!("{f}: {e}"))?));
            }
            fs::write("dist/SHA256SUMS.txt", &list).map_err(io)?;
            fs::write("dist/SHA256SUMS.txt.sig", sign_list(list.as_bytes(), &secret)?).map_err(io)?;
            let signer = signer(&public_key(&secret)?)?;
            fs::write("dist/orbyte-key.txt", &signer).map_err(io)?;
            let notes = fs::read_to_string("RELEASE-NOTES.txt").unwrap_or_default().replace('\r', "");
            let notes = notes.trim().lines().map(|l| format!("- {l}\n")).collect::<String>();
            fs::write("dist/release-page.md", format!("{notes}\n## Check your download\n\nSHA-256 of each file:\n\n```\n{list}```\n\nOrbyte's public key. It's the same for every version:\n\n```\n{signer}```\n\nThe steps are in `CHECK-DOWNLOAD.md`, in the app's docs folder and the source.\n")).map_err(io)?;
            print!("Wrote and signed dist/SHA256SUMS.txt\n{list}");
        }
        _ => return Err("Use: release setup <name/repository>, release key, release manifest <zip> <url>, or release list <file>...".into()),
    }
    Ok(())
}
