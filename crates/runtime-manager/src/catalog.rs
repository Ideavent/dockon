use crate::transport::Transport;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) const APACHE_VERSION: &str = "2.4.71-261112";
const APACHE_URL: &str =
    "https://www.apachelounge.com/download/VS18/binaries/httpd-2.4.71-261112-Win64-VS18.zip";
const APACHE_SHA512: &str = "CA0EB9067369D4E4A596A5ED7E31D53BEE70F2524B1A671AA70CC0E8E07C838726B4CD6B22249FF3180171B7B8DD011DCF44DFA38CE5005373878635EF8894F9";
const NGINX_VERSION: &str = "1.31.8";
const MEMCACHED_COMMIT: &str = "e78f75a8f8606409a090a1a88a682a1f9be47c20";
pub const REDIS_WINDOWS: &[(&str, &str)] = &[
    (
        "8.10.3",
        "af16df340525b431e9ec8dabfd625d5e7a233f82805b5418819904ea909c447f",
    ),
    (
        "8.8.3",
        "c2ebc76c007a12c96d7dd64e252a194d9e6a06fe801dfb834ca071314fd662e7",
    ),
];
pub const MEMCACHED_WINDOWS: &str = "1.6.45";
const NGINX_URL: &str = "https://nginx.org/download/nginx-1.31.8.zip";
// Release signature checked with the publisher's D6786CE303D9A9022998DC6CC8464D549AF75C0A key.
const NGINX_SHA512: &str = "12FF367208206B270E6E0FFDC979B6625502B3537613A1F8F6B2AA61FF0CBBC81682CB16DE9C2329FD4D1062A60AEC6CEEACEE5C3BFBDD79D14C94EEBD017DBD";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub runtime: String,
    pub version: String,
    pub platform: String,
    pub url: String,
    pub hash: String,
    pub hash_kind: String,
    pub format: String,
    pub prefix: String,
    pub executable: String,
    pub support: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub runtime: String,
    pub platform: String,
    pub versions: Vec<Version>,
    pub note: Option<String>,
    pub cached: bool,
    pub fetched_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Version {
    pub version: String,
    pub support: String,
}
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
pub(crate) fn node_platform() -> Result<(&'static str, &'static str)> {
    let os = match std::env::consts::OS {
        "windows" => "win",
        "macos" => "darwin",
        "linux" => "linux",
        _ => bail!("Unsupported runtime platform"),
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        _ => bail!("Unsupported runtime architecture"),
    };
    Ok((os, arch))
}

fn node_binary_available(entry: &Value, os: &str, arch: &str) -> bool {
    let capability = match os {
        "darwin" => format!("osx-{arch}-tar"),
        "win" => format!("win-{arch}-zip"),
        _ => format!("{os}-{arch}"),
    };
    entry["files"]
        .as_array()
        .is_some_and(|files| files.iter().any(|file| file.as_str() == Some(&capability)))
}

#[cfg(test)]
#[test]
fn filters_node_releases_by_native_binary() {
    let release = serde_json::json!({"files": ["osx-x64-tar", "osx-arm64-pkg", "win-x64-zip", "linux-arm64"]});
    assert!(node_binary_available(&release, "darwin", "x64"));
    assert!(!node_binary_available(&release, "darwin", "arm64"));
    assert!(node_binary_available(&release, "win", "x64"));
    assert!(node_binary_available(&release, "linux", "arm64"));
}

fn parse_version(value: &str) -> Option<semver::Version> {
    semver::Version::parse(value.trim_start_matches('v').trim_start_matches("go")).ok()
}

pub(crate) fn suggest_update<'a>(current: &str, candidates: &[&'a str]) -> Option<(&'a str, bool)> {
    let current = parse_version(current)?;
    candidates
        .iter()
        .filter_map(|&label| {
            let version = parse_version(label)?;
            if !version.pre.is_empty() || version.cmp_precedence(&current).is_le() {
                return None;
            }
            Some((version.major == current.major, version, label))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp_precedence(&b.1)))
        .map(|(same_major, _, label)| (label, same_major))
}

#[cfg(test)]
#[test]
fn prefers_newest_stable_update_within_current_major() {
    assert_eq!(
        suggest_update(
            "v22.9.0",
            &["22.9.0+metadata", "22.10.0", "22.11.0-rc.1", "24.0.0"]
        ),
        Some(("22.10.0", true))
    );
    assert_eq!(
        suggest_update("go1.25.1", &["1.25.0", "2.0.0"]),
        Some(("2.0.0", false))
    );
    assert_eq!(
        suggest_update("22.9.0", &["22.9.0+metadata", "23.0.0-rc.1"]),
        None
    );
}

fn version_key(value: &str) -> semver::Version {
    parse_version(value).unwrap_or_else(|| semver::Version::new(0, 0, 0))
}
pub async fn versions(http: &Transport, runtime: &str) -> Result<(Vec<Version>, Option<String>)> {
    if matches!(
        runtime,
        "composer" | "flutter" | "java" | "python" | "android-tools"
    ) {
        return Ok((crate::sdk::versions(http, runtime).await?, None));
    }
    if matches!(runtime, "redis" | "memcached") {
        let versions = if cfg!(all(windows, target_arch = "x86_64")) {
            let tags: Vec<_> = if runtime == "redis" {
                REDIS_WINDOWS.iter().map(|(tag, _)| *tag).collect()
            } else {
                vec![MEMCACHED_WINDOWS]
            };
            tags.into_iter()
                .map(|version| Version {
                    version: version.into(),
                    support: "publisher_release".into(),
                })
                .collect()
        } else {
            Vec::new()
        };
        return Ok((
            versions,
            Some("Portable Windows x64 cache packages for local development.".into()),
        ));
    }
    if runtime == "apache" {
        let windows_x64 = cfg!(all(target_os = "windows", target_arch = "x86_64"));
        let versions = if windows_x64 {
            vec![Version {
                version: APACHE_VERSION.into(),
                support: "publisher_release".into(),
            }]
        } else {
            Vec::new()
        };
        let note = if windows_x64 {
            "Apache Lounge Win64. Requires the Microsoft Visual C++ Redistributable."
        } else if cfg!(target_os = "macos") {
            "The macOS installer includes Apache. The bundled version appears when installed."
        } else {
            "Managed Apache is available on Windows x64. Select a system Apache executable on this platform."
        };
        return Ok((versions, Some(note.into())));
    }
    if runtime == "nginx" {
        let versions = cfg!(all(target_os = "windows", target_arch = "x86_64"))
            .then(|| Version {
                version: NGINX_VERSION.into(),
                support: "publisher_release".into(),
            })
            .into_iter()
            .collect();
        let note = if cfg!(windows) {
            "The publisher classifies Nginx for Windows as beta. The managed package targets Windows x64."
        } else if cfg!(target_os = "macos") {
            "The macOS installer includes Nginx. The bundled version appears when installed."
        } else {
            "Select a system Nginx executable on this platform."
        };
        return Ok((versions, Some(note.into())));
    }
    let mut result=match runtime {
        "node"=>{
            let (os, arch) = node_platform()?;
            let index:Vec<Value>=http.json("https://nodejs.org/dist/index.json").await?;
            let schedule = tokio::time::timeout(
                std::time::Duration::from_secs(4),
                http.json::<Value>("https://raw.githubusercontent.com/nodejs/Release/main/schedule.json"),
            ).await.ok().and_then(Result::ok);
            let today=chrono::Utc::now().format("%Y-%m-%d").to_string();
            index.into_iter().filter(|entry|node_binary_available(entry, os, arch)).filter_map(|entry|{let value=entry["version"].as_str()?.trim_start_matches('v');let version=semver::Version::parse(value).ok()?;if !version.pre.is_empty(){return None;}
                let end=schedule.as_ref().and_then(|schedule|schedule[format!("v{}",version.major)]["end"].as_str());
                Some(Version{version:value.into(),support:if end.is_some_and(|date|date<today.as_str()){"eol"}else if end.is_none(){"publisher_release_support_unverified"}else if entry["lts"].is_string(){"lts"}else{"current"}.into()})}).collect()
        }
        "php" | "php-cgi"=>{
            if !cfg!(all(windows, target_arch = "x86_64")) {
                let note = if cfg!(target_os = "macos") {
                    "The macOS installer includes PHP and PHP CGI. The bundled version appears when installed."
                } else {
                    "Select a system PHP executable on this platform."
                };
                return Ok((vec![], Some(note.into())));
            }
            let index:Value=http.json("https://windows.php.net/downloads/releases/releases.json").await?;
            index.as_object().context("Invalid PHP catalog")?.values().filter_map(|entry|Some(Version{version:entry["version"].as_str()?.into(),support:"publisher_release_support_unverified".into()})).collect()
        }
        "dotnet"=>{
            let index:Value=http.json("https://builds.dotnet.microsoft.com/dotnet/release-metadata/releases-index.json").await?;
            let mut versions=BTreeMap::new();
            for channel in index["releases-index"].as_array().context("Invalid .NET catalog")?.iter().filter(|v|matches!(v["support-phase"].as_str(),Some("active"|"maintenance"))) {
                let releases:Value=http.json(channel["releases.json"].as_str().context("Missing .NET release URL")?).await?;
                for release in releases["releases"].as_array().context("Invalid .NET releases")?{
                    let sdks=release["sdks"].as_array().cloned().unwrap_or_else(||vec![release["sdk"].clone()]);
                    for sdk in sdks{if let Some(version)=sdk["version"].as_str(){if semver::Version::parse(version).is_ok_and(|v|v.pre.is_empty()){versions.insert(version.to_owned(),Version{version:version.into(),support:channel["release-type"].as_str().unwrap_or("unknown").into()});}}}
                }
            }versions.into_values().collect()
        }
        "go"=>{let index:Vec<Value>=http.json("https://go.dev/dl/?mode=json&include=all").await?;index.into_iter().filter(|v|v["stable"].as_bool()==Some(true)).filter_map(|v|Some(Version{version:v["version"].as_str()?.trim_start_matches("go").into(),support:"publisher_release".into()})).collect()}
        "caddy"=>{let release=http.response("https://github.com/caddyserver/caddy/releases/latest").await?;let version=release.url().as_str().strip_prefix("https://github.com/caddyserver/caddy/releases/tag/v").context("Unexpected Caddy release redirect")?;semver::Version::parse(version)?;vec![Version{version:version.into(),support:"publisher_release".into()}]}
        _=>return Ok((vec![],Some("Managed downloads are not implemented for this runtime; explicit system runtime import is available for supported executable profiles".into())))
    };
    result.sort_by_key(|value| std::cmp::Reverse(version_key(&value.version)));
    result.dedup_by(|a, b| a.version == b.version);
    result.truncate(200);
    Ok((result, None))
}
pub async fn artifact(http: &Transport, runtime: &str, version: &str) -> Result<Artifact> {
    if matches!(
        runtime,
        "composer" | "flutter" | "java" | "python" | "android-tools"
    ) {
        return crate::sdk::artifact(http, runtime, version).await;
    }
    let (os, arch) = node_platform()?;
    let mut value = Artifact {
        runtime: runtime.into(),
        version: version.into(),
        platform: platform(),
        url: String::new(),
        hash: String::new(),
        hash_kind: "sha256".into(),
        format: if os == "win" { "zip" } else { "tar.gz" }.into(),
        prefix: String::new(),
        executable: String::new(),
        support: "publisher_release".into(),
    };
    match runtime {
        "redis" | "memcached" => {
            if (os, arch) != ("win", "x64") {
                bail!("Managed Windows caches require Windows x64");
            }
            if runtime == "redis" {
                let (_, hash) = REDIS_WINDOWS
                    .iter()
                    .find(|(tag, _)| *tag == version)
                    .context("Unknown Redis for Windows version")?;
                let name = format!("Redis-{version}-Windows-x64-msys2");
                value.url = format!("https://github.com/redis-windows/redis-windows/releases/download/{version}/{name}.zip");
                value.prefix = name;
                value.hash = (*hash).into();
                value.executable = "redis-server.exe".into();
            } else {
                if version != MEMCACHED_WINDOWS {
                    bail!("Unknown Memcached for Windows version");
                }
                value.url =
                    format!("https://codeload.github.com/nono303/memcached/zip/{MEMCACHED_COMMIT}");
                value.prefix = format!("memcached-{MEMCACHED_COMMIT}");
                value.hash =
                    "380362e17c7454d91b9ebcdbfafa835fa5fda4d8ee2dfb5d4bb7e1293b7bfc59".into();
                value.executable = "libevent-2.1/x64/memcached.exe".into();
            }
        }
        "node" => {
            let index: Vec<Value> = http.json("https://nodejs.org/dist/index.json").await?;
            let selected = index
                .iter()
                .find(|v| v["version"].as_str() == Some(&format!("v{version}")))
                .context("Node.js version is not in the publisher catalog")?;
            if !semver::Version::parse(version)?.pre.is_empty() {
                bail!("Prerelease runtime installation is not enabled");
            }
            if !node_binary_available(selected, os, arch) {
                bail!("Publisher has no Node.js binary for this platform");
            }
            value.prefix = format!("node-v{version}-{os}-{arch}");
            let filename = format!("{}.{}", value.prefix, value.format);
            value.url = format!("https://nodejs.org/dist/v{version}/{filename}");
            value.hash = checksum(
                &http
                    .text(&format!(
                        "https://nodejs.org/dist/v{version}/SHASUMS256.txt"
                    ))
                    .await?,
                &filename,
            )?;
            value.executable = if os == "win" { "node.exe" } else { "bin/node" }.into();
        }
        "php" | "php-cgi" => {
            if os != "win" || arch != "x64" {
                bail!("Managed PHP is unavailable on this platform");
            }
            let index: Value = http
                .json("https://windows.php.net/downloads/releases/releases.json")
                .await?;
            let selected = index
                .as_object()
                .context("Invalid PHP catalog")?
                .values()
                .find(|v| v["version"].as_str() == Some(version))
                .context("PHP version is not in the publisher catalog")?;
            let package = selected
                .as_object()
                .context("Invalid PHP release")?
                .iter()
                .find(|(key, _)| key.starts_with("nts-") && key.ends_with("-x64"))
                .map(|(_, v)| v)
                .context("PHP NTS x64 artifact unavailable")?;
            let filename = package["zip"]["path"]
                .as_str()
                .context("Missing PHP archive")?;
            safe_filename(filename)?;
            value.url = format!("https://windows.php.net/downloads/releases/{filename}");
            value.hash = package["zip"]["sha256"]
                .as_str()
                .context("Missing PHP digest")?
                .into();
            value.executable = format!("{runtime}.exe");
        }
        "dotnet" => {
            let parsed = semver::Version::parse(version)?;
            if !parsed.pre.is_empty() {
                bail!("Prerelease SDK installation is not enabled");
            }
            let releases:Value=http.json(&format!("https://builds.dotnet.microsoft.com/dotnet/release-metadata/{}.{}/releases.json",parsed.major,parsed.minor)).await?;
            let rid = format!(
                "{}-{arch}",
                match os {
                    "win" => "win",
                    "darwin" => "osx",
                    _ => "linux",
                }
            );
            let mut file = None;
            for release in releases["releases"]
                .as_array()
                .context("Invalid .NET releases")?
            {
                let sdks = release["sdks"]
                    .as_array()
                    .cloned()
                    .unwrap_or_else(|| vec![release["sdk"].clone()]);
                for sdk in sdks
                    .iter()
                    .filter(|s| s["version"].as_str() == Some(version))
                {
                    file = sdk["files"]
                        .as_array()
                        .and_then(|files| {
                            files.iter().find(|f| {
                                f["rid"].as_str() == Some(&rid)
                                    && f["url"]
                                        .as_str()
                                        .is_some_and(|u| u.ends_with(&value.format))
                            })
                        })
                        .cloned();
                    if file.is_some() {
                        break;
                    }
                }
                if file.is_some() {
                    break;
                }
            }
            let file = file.context("SDK archive unavailable for this version/platform")?;
            value.url = file["url"]
                .as_str()
                .context("Missing SDK download URL")?
                .into();
            value.hash = file["hash"]
                .as_str()
                .context("Missing SDK SHA-512 digest")?
                .into();
            value.hash_kind = "sha512".into();
            value.executable = if os == "win" { "dotnet.exe" } else { "dotnet" }.into();
        }
        "go" => {
            let index: Vec<Value> = http
                .json("https://go.dev/dl/?mode=json&include=all")
                .await?;
            let selected = index
                .iter()
                .find(|v| {
                    v["version"].as_str() == Some(&format!("go{version}"))
                        && v["stable"].as_bool() == Some(true)
                })
                .context("Go version unavailable")?;
            let go_os = if os == "win" { "windows" } else { os };
            let go_arch = if arch == "x64" { "amd64" } else { arch };
            let file = selected["files"]
                .as_array()
                .and_then(|files| {
                    files.iter().find(|f| {
                        f["os"].as_str() == Some(go_os)
                            && f["arch"].as_str() == Some(go_arch)
                            && f["kind"].as_str() == Some("archive")
                    })
                })
                .context("Go artifact unavailable on this platform")?;
            let filename = file["filename"].as_str().context("Missing Go filename")?;
            safe_filename(filename)?;
            value.url = format!("https://go.dev/dl/{filename}");
            value.hash = file["sha256"].as_str().context("Missing Go digest")?.into();
            value.prefix = "go".into();
            value.executable = if os == "win" { "bin/go.exe" } else { "bin/go" }.into();
        }
        "nginx" => {
            if (os, arch) != ("win", "x64") || version != NGINX_VERSION {
                bail!("This managed Nginx package is only available for Windows x64");
            }
            value.url = NGINX_URL.into();
            value.hash = NGINX_SHA512.into();
            value.hash_kind = "sha512".into();
            value.executable = format!("nginx-{version}/nginx.exe");
        }
        "apache" => {
            if (os, arch) != ("win", "x64") || version != APACHE_VERSION {
                bail!("This Apache Lounge package is only available for Windows x64");
            }
            value.url = APACHE_URL.into();
            value.hash = APACHE_SHA512.into();
            value.hash_kind = "sha512".into();
            value.format = "zip".into();
            value.executable = "Apache24/bin/httpd.exe".into();
        }
        "caddy" => {
            semver::Version::parse(version)?;
            let caddy_os = if os == "darwin" {
                "mac"
            } else if os == "win" {
                "windows"
            } else {
                os
            };
            let caddy_arch = if arch == "x64" { "amd64" } else { arch };
            let filename = format!("caddy_{version}_{caddy_os}_{caddy_arch}.{}", value.format);
            let release =
                format!("https://github.com/caddyserver/caddy/releases/download/v{version}");
            value.url = format!("{release}/{filename}");
            value.hash = checksum(
                &http
                    .text(&format!("{release}/caddy_{version}_checksums.txt"))
                    .await?,
                &filename,
            )?;
            value.executable = if os == "win" { "caddy.exe" } else { "caddy" }.into();
            // Caddy's official release manifest uses SHA-512.
            value.hash_kind = "sha512".into();
        }
        _ => bail!("Managed installer is not implemented for this runtime"),
    }
    let length = if value.hash_kind == "sha512" { 128 } else { 64 };
    if value.hash.len() != length || !value.hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("Publisher supplied an invalid artifact digest");
    }
    Ok(value)
}
fn checksum(text: &str, filename: &str) -> Result<String> {
    text.lines()
        .find_map(|line| {
            let mut parts = line.split_whitespace();
            let hash = parts.next()?;
            let name = parts.next()?.trim_start_matches('*');
            (name == filename).then(|| hash.to_owned())
        })
        .context("Artifact is absent from publisher checksum manifest")
}
fn safe_filename(name: &str) -> Result<()> {
    if name.is_empty()
        || name.contains(['/', '\\', ':'])
        || name.contains("..")
        || name.chars().any(char::is_control)
    {
        bail!("Invalid publisher artifact filename");
    }
    Ok(())
}

#[cfg(test)]
mod catalog_tests {
    use super::*;

    #[test]
    fn checksum_parses_standard_and_star_prefixed_manifests() {
        let manifest = "\
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  node-v22.10.0-win-x64.zip
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb *caddy_2.11.0_windows_amd64.zip

malformed-line-without-filename
cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc  other-node-v22.10.0-win-x64.zip
";
        assert_eq!(
            checksum(manifest, "node-v22.10.0-win-x64.zip").unwrap(),
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        );
        assert_eq!(
            checksum(manifest, "caddy_2.11.0_windows_amd64.zip").unwrap(),
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
        );
        assert!(checksum(manifest, "missing.zip").is_err());
        assert!(checksum(manifest, "win-x64.zip").is_err());
    }

    #[test]
    fn safe_filename_rejects_traversal_and_control_characters() {
        for valid in [
            "php-8.4.5-nts-Win32-vs17-x64.zip",
            "go1.24.0.windows-amd64.zip",
            "caddy_2.11.9_mac_arm64.tar.gz",
        ] {
            safe_filename(valid).unwrap();
        }
        for invalid in [
            "",
            "../evil.zip",
            "a..b.zip",
            "nested/file.zip",
            r"nested\file.zip",
            "C:file.zip",
            "file\n.zip",
            "file\r.zip",
            "file\0.zip",
        ] {
            assert!(
                safe_filename(invalid).is_err(),
                "expected rejection for {invalid:?}"
            );
        }
    }
}
