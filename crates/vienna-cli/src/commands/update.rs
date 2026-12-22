use serde_json::Value;

use crate::cli::VERSION;
use crate::commands;
use crate::error::{Result, ViennaError};
use crate::output;

const REPO_API: &str = "https://api.github.com/repos/live-by-unix/vienna/releases/latest";
const RELEASES_URL: &str = "https://github.com/live-by-unix/vienna/releases";

#[derive(Debug)]
struct Release {
    tag: String,
    name: String,
    body: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug)]
struct ReleaseAsset {
    name: String,
    url: String,
    digest: Option<String>,
}

fn current_version() -> semver_like::Version {
    semver_like::parse(VERSION).unwrap_or(semver_like::Version {
        major: 0,
        minor: 0,
        patch: 0,
    })
}

/// Minimal semver comparison — avoids pulling a full semver crate for one check.
mod semver_like {
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Version {
        pub major: u64,
        pub minor: u64,
        pub patch: u64,
    }

    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim_start_matches('v');
        let core = s.split(['-', '+']).next()?;
        let mut it = core.split('.');
        Some(Version {
            major: it.next()?.parse().ok()?,
            minor: it.next().unwrap_or("0").parse().ok()?,
            patch: it.next().unwrap_or("0").parse().ok()?,
        })
    }
}

/// `vienna update` — check for and install official releases.
pub async fn run(check_only: bool) -> Result<()> {
    output::heading("Vienna update");
    println!("  Installed: v{VERSION}");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| ViennaError::Other(e.to_string()))?;

    let resp = client
        .get(REPO_API)
        .header("User-Agent", concat!("vienna/", env!("CARGO_PKG_VERSION")))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| ViennaError::Network(format!("cannot reach GitHub: {e}")))?;
    if resp.status().as_u16() == 404 {
        println!("  No releases published yet. Latest info: {RELEASES_URL}");
        return Ok(());
    }
    if !resp.status().is_success() {
        return Err(ViennaError::Network(format!(
            "GitHub API HTTP {}",
            resp.status()
        )));
    }
    let body: Value = resp
        .json()
        .await
        .map_err(|e| ViennaError::Network(format!("bad release response: {e}")))?;

    let release = Release {
        tag: body
            .get("tag_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        name: body
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        body: body
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        assets: body
            .get("assets")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| {
                        Some(ReleaseAsset {
                            name: a.get("name")?.as_str()?.to_string(),
                            url: a.get("browser_download_url")?.as_str()?.to_string(),
                            digest: a.get("digest").and_then(|d| d.as_str()).map(String::from),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
    };

    let latest = semver_like::parse(&release.tag);
    let current = current_version();
    println!("  Latest:  {}", release.tag);

    match latest {
        Some(v) if v > current => {
            output::ok(&format!(
                "Update available: v{} → v{}",
                VERSION, release.tag
            ));
        }
        Some(_) => {
            println!("  You are on the latest version.");
            return Ok(());
        }
        None => {
            println!("  Could not parse latest tag; showing info anyway.");
        }
    }

    if check_only {
        return Ok(());
    }
    if !commands_tty() {
        println!("  Run without --check in a terminal to install the update.");
        return Ok(());
    }

    // Pick the asset matching this platform.
    let want = target_asset_name();
    let asset = release.assets.iter().find(|a| a.name == want).or_else(|| {
        release
            .assets
            .iter()
            .find(|a| a.name.contains(&want[..want.len().saturating_sub(4)]))
    });
    let Some(asset) = asset else {
        println!("  No prebuilt binary for this platform ({want}).");
        println!("  Build from source: https://github.com/live-by-unix/vienna#development");
        return Ok(());
    };

    println!("\n  Found asset: {}", asset.name);
    if !commands::confirm(&format!("Download and install Vienna {}?", release.tag))? {
        println!("  Update cancelled.");
        return Ok(());
    }

    // Download to temp file.
    let tmp = std::env::temp_dir().join(&asset.name);
    let bytes = client
        .get(&asset.url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| ViennaError::Network(format!("download failed: {e}")))?
        .bytes()
        .await
        .map_err(|e| ViennaError::Network(format!("download read failed: {e}")))?;

    // Verify checksum if the release provides one in a checksums asset.
    verify_checksum(&client, &release, &asset.name, &bytes).await?;

    std::fs::write(&tmp, &bytes)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&tmp)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&tmp, perms)?;
    }

    // Smoke test the downloaded binary before replacing the running one.
    let smoke = tokio::process::Command::new(&tmp)
        .arg("version")
        .output()
        .await
        .map_err(|e| ViennaError::Other(format!("cannot execute downloaded binary: {e}")))?;
    if !smoke.status.success() {
        let _ = std::fs::remove_file(&tmp);
        return Err(ViennaError::Other(
            "downloaded binary failed smoke test — update aborted".into(),
        ));
    }

    // Replace current executable.
    let exe = std::env::current_exe()?;
    let backup = exe.with_extension("old");
    std::fs::rename(&exe, &backup)?;
    if let Err(e) = std::fs::copy(&tmp, &exe) {
        let _ = std::fs::rename(&backup, &exe);
        return Err(ViennaError::Io(e));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&exe)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&exe, perms)?;
    }
    let _ = std::fs::remove_file(&tmp);
    println!(
        "\n  Updated to {}. Previous binary saved as {}",
        release.tag,
        backup.display()
    );
    println!("  You may delete the backup once you've verified the new version.");
    Ok(())
}

fn commands_tty() -> bool {
    use std::io::IsTerminal;
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

fn target_asset_name() -> String {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let (os_part, ext) = match os {
        "macos" => ("apple-darwin", "tar.gz"),
        "linux" => ("unknown-linux-gnu", "tar.gz"),
        "windows" => ("pc-windows-msvc", "zip"),
        other => (other, "tar.gz"),
    };
    let arch_part = arch;
    format!("vienna-{arch_part}-{os_part}.{ext}")
}

/// If the release ships a SHA256SUMS file, verify the downloaded bytes.
async fn verify_checksum(
    client: &reqwest::Client,
    release: &Release,
    asset_name: &str,
    bytes: &[u8],
) -> Result<()> {
    let sums_asset = release
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS" || a.name == "SHA256SUMS.txt");
    let Some(sums_asset) = sums_asset else {
        println!("  (no checksum file in release — skipping verification)");
        return Ok(());
    };
    let text = client
        .get(&sums_asset.url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| ViennaError::Network(format!("checksum download failed: {e}")))?
        .text()
        .await
        .map_err(|e| ViennaError::Network(e.to_string()))?;
    let expected = text
        .lines()
        .find_map(|l| {
            l.split_whitespace()
                .find(|w| w.ends_with(asset_name))
                .map(|_| l)
        })
        .and_then(|l| l.split_whitespace().next())
        .map(String::from);
    let Some(expected) = expected else {
        println!("  (asset not listed in checksums — skipping verification)");
        return Ok(());
    };
    let actual = sha256_hex(bytes);
    if actual.eq_ignore_ascii_case(&expected) {
        output::ok("checksum verified (SHA-256)");
        Ok(())
    } else {
        Err(ViennaError::Other(format!(
            "checksum mismatch! expected {expected}, got {actual} — aborting update"
        )))
    }
}

fn sha256_hex(data: &[u8]) -> String {
    // Minimal SHA-256 implementation to avoid a new dependency for one hash.
    sha256::digest(data)
}

mod sha256 {
    // Compact public-domain-style SHA-256.
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    pub fn digest(data: &[u8]) -> String {
        let mut h: [u32; 8] = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
            0x5be0cd19,
        ];
        let bitlen = (data.len() as u64) * 8;
        let mut msg = data.to_vec();
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bitlen.to_be_bytes());
        for chunk in msg.chunks(64) {
            let mut w = [0u32; 64];
            for i in 0..16 {
                w[i] = u32::from_be_bytes([
                    chunk[i * 4],
                    chunk[i * 4 + 1],
                    chunk[i * 4 + 2],
                    chunk[i * 4 + 3],
                ]);
            }
            for i in 16..64 {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i] = w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1);
            }
            let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
                (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = hh
                    .wrapping_add(s1)
                    .wrapping_add(ch)
                    .wrapping_add(K[i])
                    .wrapping_add(w[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                hh = g;
                g = f;
                f = e;
                e = d.wrapping_add(t1);
                d = c;
                c = b;
                b = a;
                a = t1.wrapping_add(t2);
            }
            h[0] = h[0].wrapping_add(a);
            h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c);
            h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e);
            h[5] = h[5].wrapping_add(f);
            h[6] = h[6].wrapping_add(g);
            h[7] = h[7].wrapping_add(hh);
        }
        h.iter().map(|x| format!("{x:08x}")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn version_parse() {
        assert_eq!(
            semver_like::parse("v1.2.3"),
            Some(semver_like::Version {
                major: 1,
                minor: 2,
                patch: 3
            })
        );
        assert!(semver_like::parse("1.0").is_some());
        assert!(semver_like::parse("garbage").is_none());
    }
}
