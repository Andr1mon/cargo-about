use super::ClarificationFile;
use anyhow::Context as _;
use semver::Version;

pub fn get(krate: &crate::Krate) -> anyhow::Result<Option<super::Clarification>> {
    if krate.name != "ring" {
        return Ok(None);
    }

    // Older versions of ring tend to get yanked so instead of covering all versions
    // we just cover the known layouts.
    let v0_17_14 = Version::new(0, 17, 14);
    if krate.version >= v0_17_14 {
        return Ok(Some(super::Clarification {
            license: spdx::Expression::parse("Apache-2.0 AND ISC")
                .context("failed to parse license expression")?,
            override_git_commit: None,
            files: vec![
                // ISC license for ring's own code
                ClarificationFile {
                    path: "LICENSE-other-bits".into(),
                    license: Some(
                        spdx::Expression::parse("ISC")
                            .context("failed to parse license expression")?,
                    ),
                    checksum: "f025ccfb7dfb6bdfedc75ca0f67acc69e6fb4998143d834f7c2f38a29989680f"
                        .to_owned(),
                    start: None,
                    end: None,
                },
                // Apache-2.0 license for code sourced from BoringSSL
                ClarificationFile {
                    path: "LICENSE-BoringSSL".into(),
                    license: Some(
                        spdx::Expression::parse("Apache-2.0")
                            .context("failed to parse license expression")?,
                    ),
                    checksum: "005fc765ddc5115da796cca915baa9557abae13ff35e0a47c47affc56f6c414d"
                        .to_owned(),
                    start: None,
                    end: None,
                },
                // Apache-2.0 option for vendored once_cell code
                ClarificationFile {
                    path: "src/polyfill/once_cell/LICENSE-APACHE".into(),
                    license: Some(
                        spdx::Expression::parse("Apache-2.0")
                            .context("failed to parse license expression")?,
                    ),
                    checksum: "a60eea817514531668d7e00765731449fe14d059d3249e0bc93b36de45f759f2"
                        .to_owned(),
                    start: None,
                    end: None,
                },
                // Apache-2.0 license for vendored third_party/fiat code
                ClarificationFile {
                    path: "third_party/fiat/LICENSE".into(),
                    license: Some(
                        spdx::Expression::parse("Apache-2.0")
                            .context("failed to parse license expression")?,
                    ),
                    checksum: "9eacbcb81be660840c714a560a9d65ba07913db98dd4baf969f78dd499fdd60f"
                        .to_owned(),
                    start: None,
                    end: None,
                },
            ],
            git: Vec::new(),
        }));
    }

    let min_version = Version::new(0, 16, 0);
    let max_legacy_version = Version::new(0, 17, 0);
    anyhow::ensure!(
        krate.version >= min_version && krate.version < max_legacy_version,
        "version {} is not covered, please file a PR to add it",
        krate.version
    );

    Ok(Some(super::Clarification {
        license: spdx::Expression::parse("ISC AND OpenSSL AND MIT")
            .context("failed to parse license expression")?,
        override_git_commit: None,
        files: vec![
            // This is the ISC license that actually applies to most/all of the rust code
            ClarificationFile {
                path: "LICENSE".into(),
                license: Some(
                    spdx::Expression::parse("ISC").context("failed to parse license expression")?,
                ),
                checksum: "ad5273d2df002d688c00405426acc3eaeba3d83333c61fc0bad7e878a889a65c"
                    .to_owned(),
                start: Some("   Copyright 2015-2016 Brian Smith.".to_owned()),
                end: Some("CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.".to_owned()),
            },
            // This is the license that applies to most of the code inherited from OpenSSL, via BoringSSL
            ClarificationFile {
                path: "LICENSE".into(),
                license: Some(
                    spdx::Expression::parse("OpenSSL")
                        .context("failed to parse license expression")?,
                ),
                checksum: "53552a9b197cd0db29bd085d81253e67097eedd713706e8cd2a3cc6c29850ceb"
                    .to_owned(),
                start: Some(
                    "/* ===================================================================="
                        .to_owned(),
                ),
                end: Some("\n * Hudson (tjh@cryptsoft.com).\n *\n */".to_owned()),
            },
            // This is the license for "new" code in BoringSSL
            ClarificationFile {
                path: "LICENSE".into(),
                license: Some(
                    spdx::Expression::parse("ISC").context("failed to parse license expression")?,
                ),
                checksum: "5dd6bae8b7ee15b1234a4ec7c01d9413e050cb1102e52e4ccae8de26ef63e2aa"
                    .to_owned(),
                start: Some("/* Copyright (c) 2015, Google Inc.".to_owned()),
                end: Some(
                    "\n * CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE. */\n".to_owned(),
                ),
            },
            // This is the license for the code in third_party/fiat
            ClarificationFile {
                path: "LICENSE".into(),
                license: Some(
                    spdx::Expression::parse("MIT").context("failed to parse license expression")?,
                ),
                checksum: "58f60c5a20faa9c92a535bf497d055233e46aa69e0301f6de1b7b7e4a2c5322f"
                    .to_owned(),
                start: Some("Copyright (c) 2015-2016 the fiat-crypto authors (see".to_owned()),
                end: Some("\nSOFTWARE.\n".to_owned()),
            },
        ],
        git: Vec::new(),
    }))
}

#[cfg(test)]
mod test {
    use super::*;
    use krates::cm;

    fn ring_krate(version: &str) -> crate::Krate {
        crate::Krate(cm::Package {
            name: "ring".to_owned(),
            version: Version::parse(version).unwrap(),
            authors: Vec::new(),
            id: cm::PackageId {
                repr: format!("ring {version}"),
            },
            source: None,
            description: None,
            dependencies: Vec::new(),
            license: None,
            license_file: None,
            targets: Vec::new(),
            features: std::collections::BTreeMap::new(),
            manifest_path: "Cargo.toml".into(),
            categories: Vec::new(),
            keywords: Vec::new(),
            readme: None,
            repository: None,
            homepage: None,
            documentation: None,
            edition: cm::Edition::E2021,
            metadata: serde_json::Value::Null,
            links: None,
            publish: None,
            default_run: None,
            rust_version: None,
        })
    }

    #[test]
    fn covers_ring_0_17_14_split_license_files() {
        let clarification = get(&ring_krate("0.17.14"))
            .expect("ring 0.17.14 should be covered")
            .expect("should return a clarification for ring");

        assert_eq!(clarification.license.as_ref(), "Apache-2.0 AND ISC");
        let paths: Vec<&str> = clarification
            .files
            .iter()
            .map(|f| f.path.as_str())
            .collect();
        assert_eq!(
            paths,
            vec![
                "LICENSE-other-bits",
                "LICENSE-BoringSSL",
                "src/polyfill/once_cell/LICENSE-APACHE",
                "third_party/fiat/LICENSE",
            ]
        );
        assert!(clarification.git.is_empty());
    }

    #[test]
    fn preserves_legacy_ring_0_16_layout() {
        let clarification = get(&ring_krate("0.16.20"))
            .expect("ring 0.16.20 should be covered")
            .expect("should return a clarification for ring");

        assert_eq!(clarification.license.as_ref(), "ISC AND OpenSSL AND MIT");
        assert!(clarification.files.iter().all(|f| f.path == "LICENSE"));
    }

    #[test]
    fn rejects_uncovered_ring_versions() {
        assert!(get(&ring_krate("0.15.0")).is_err());
        assert!(get(&ring_krate("0.17.13")).is_err());
    }
}
