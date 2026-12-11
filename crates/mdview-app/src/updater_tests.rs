use super::*;

const MANIFEST: &str = r#"{
    "version": "0.9.0",
    "notes": "Release",
    "channel": "stable",
    "assets": [
        {"name": "mdview_0.9.0_amd64.deb", "url": "mdview_0.9.0_amd64.deb", "sha256": "abc", "size": 1}
    ]
}"#;

#[test]
fn manifests_parse_and_versions_compare() {
    let manifest = parse_manifest(MANIFEST).expect("manifest");
    assert_eq!(manifest.version, "0.9.0");
    assert!(version_is_newer("0.9.0", "0.8.0"));
    assert!(!version_is_newer("0.8.0", "0.9.0"));
    assert!(!version_is_newer("0.9.0", "0.9.0"));
    assert!(version_is_newer("1.0.0", "0.99.9"));
}

#[test]
fn prerelease_versions_sort_before_the_release() {
    assert!(version_is_newer("1.0.0-rc.1", "1.0.0-rc.0"));
    assert!(version_is_newer("1.0.0-rc.0", "0.14.0"));
    assert!(version_is_newer("1.0.0", "1.0.0-rc.0"));
    assert!(!version_is_newer("1.0.0-rc.0", "1.0.0"));
    assert!(!version_is_newer("1.0.0-rc.0", "1.0.0-rc.0"));
    assert!(version_is_newer("1.0.0-rc.10", "1.0.0-rc.2"));
    assert!(version_is_newer("1.0.0-beta", "1.0.0-alpha"));
}

#[test]
fn a_stable_build_is_never_offered_a_prerelease() {
    assert!(!update_is_offered("1.0.0-rc.13", "1.0.0"));
    assert!(!update_is_offered("1.0.0-beta.1", "0.9.0"));
    assert!(update_is_offered("1.0.0", "1.0.0-rc.12"));
    assert!(update_is_offered("1.0.0-rc.13", "1.0.0-rc.12"));
    assert!(update_is_offered("1.1.0", "1.0.0"));
    assert!(!update_is_offered("1.0.0", "1.0.0"));
}

#[test]
fn asset_urls_are_resolved_against_the_manifest() {
    assert_eq!(
        absolute_url("https://example.com/releases/latest.json", "a.deb"),
        "https://example.com/releases/a.deb"
    );
    assert_eq!(
        absolute_url("https://example.com/latest.json", "https://cdn.example/a.deb"),
        "https://cdn.example/a.deb"
    );
}

#[test]
fn a_local_manifest_and_asset_round_trip() {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    let payload = b"update-payload";
    let mut hasher = Sha256::new();
    hasher.update(payload);
    let digest = format!("{:x}", hasher.finalize());
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
    let address = listener.local_addr().expect("address");
    let manifest = format!(
        r#"{{"version":"9.9.9","notes":"Test","assets":[{{"name":"update.bin","url":"update.bin","sha256":"{digest}","size":{}}}]}}"#,
        payload.len()
    );
    let server = std::thread::spawn(move || {
        for _ in 0..2 {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut request = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                request.push_str(&line);
                if line == "\r\n" {
                    break;
                }
            }
            if request.starts_with("GET /latest.json") {
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    manifest.len(),
                    manifest
                );
                let _ = stream.write_all(response.as_bytes());
            } else {
                let response = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", payload.len());
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.write_all(payload);
            }
            let _ = stream.flush();
        }
    });
    let url = format!("http://{address}/latest.json");
    let manifest = fetch_manifest(&url).expect("manifest");
    let asset = select_asset(&manifest).expect("asset");
    let path = download_asset(&url, asset).expect("download");
    assert_eq!(std::fs::read(&path).expect("read"), payload);
    let _ = std::fs::remove_file(path);
    server.join().expect("server");
}

#[cfg(target_os = "linux")]
#[test]
fn linux_builds_pick_their_installed_package_format() {
    let manifest = parse_manifest(
        r#"{"version": "2.0.0", "assets": [
            {"name": "MD-View-2.0.0-x86_64.AppImage", "url": "a", "sha256": "", "size": 1},
            {"name": "mdview_2.0.0_amd64.deb", "url": "b", "sha256": "", "size": 1},
            {"name": "mdview-2.0.0-1.x86_64.rpm", "url": "c", "sha256": "", "size": 1},
            {"name": "MD-View-2.0.0-linux-x86_64.flatpak", "url": "d", "sha256": "", "size": 1},
            {"name": "mdview-2.0.0-linux-x86_64.tar.gz", "url": "e", "sha256": "", "size": 1}
        ]}"#,
    );
    assert!(manifest.is_ok(), "manifest should parse");
    if let Ok(manifest) = manifest {
        let pick = |linux| select_asset_for(&manifest, false, linux).map(|asset| asset.name.as_str());
        assert_eq!(
            pick(crate::install::LinuxInstall::Debian),
            Some("mdview_2.0.0_amd64.deb")
        );
        assert_eq!(
            pick(crate::install::LinuxInstall::Rpm),
            Some("mdview-2.0.0-1.x86_64.rpm")
        );
        assert_eq!(
            pick(crate::install::LinuxInstall::AppImage),
            Some("MD-View-2.0.0-x86_64.AppImage")
        );
        assert_eq!(
            pick(crate::install::LinuxInstall::Flatpak),
            Some("MD-View-2.0.0-linux-x86_64.flatpak")
        );
        assert_eq!(
            pick(crate::install::LinuxInstall::Portable),
            Some("mdview-2.0.0-linux-x86_64.tar.gz")
        );
    }
}

#[cfg(windows)]
#[test]
fn windows7_and_windows10_builds_pick_their_own_package() {
    let manifest = parse_manifest(
        r#"{"version": "2.0.0", "assets": [
            {"name": "MD-View-2.0.0-windows7-x86_64.zip", "url": "a", "sha256": "", "size": 1},
            {"name": "MD-View-2.0.0-windows-x86_64.msi", "url": "b", "sha256": "", "size": 1}
        ]}"#,
    )
    .expect("manifest");
    let name = |windows7| {
        select_asset_for(&manifest, windows7, crate::install::LinuxInstall::Portable).map(|asset| asset.name.as_str())
    };
    assert_eq!(name(false), Some("MD-View-2.0.0-windows-x86_64.msi"));
    assert_eq!(name(true), Some("MD-View-2.0.0-windows7-x86_64.zip"));
}

#[test]
fn checksum_verification_accepts_and_rejects() {
    let bytes = b"mdview";
    let digest = "aa1b3a7e5c24d6f0ca6a1f2f4f02c4b4f76a0d3f1a4c0f5b2e2f8a4d6c0b2e1a";
    assert!(!verify_sha256(bytes, digest));
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    assert!(verify_sha256(bytes, &format!("{:x}", hasher.finalize())));
    assert!(select_asset(&parse_manifest(MANIFEST).expect("manifest")).is_some());
}
