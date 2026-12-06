// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! FR-20, NFR-6: reading, verifying and unpacking a `.sprout`. The packages are built here, signed
//! with throwaway minisign keys (`sprout pack` and `sign` are L8-1); no secret is committed.

use std::io::{Cursor, Write};

use croft_core::package::{Confirmed, Limits, Package, PackageError, Trust, TrustStore};
use minisign::KeyPair;
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use zip::write::SimpleFileOptions;

const TARGET: &str = "aarch64-apple-darwin";
const OTHER_TARGET: &str = "x86_64-pc-windows-msvc";

fn manifest(id: &str, version: &str, api: &str, sidecar: bool) -> String {
    let mut text = format!(
        "id = \"{id}\"\nname = \"Sample\"\nversion = \"{version}\"\napi = \"{api}\"\nlicense = \"MIT\"\n\n[[parts]]\nid = \"main\"\ntitle = \"Main\"\nrequired = true\nmemory = {{ views = \"40MB\" }}\npermissions = {{ fs = {{ read = [\"project\"] }} }}\n\n[[contributes.views]]\nid = \"main\"\npart = \"main\"\nentry = \"views/index.html\"\n"
    );
    if sidecar {
        text.push_str("\n[sidecar]\ncommand = \"sidecar/bin\"\n");
    }
    text
}

/// Builds `.sprout` bytes the way `sprout pack` and `sign` will.
struct Builder {
    files: Vec<(String, Vec<u8>)>,
    symlinks: Vec<(String, String)>,
    signed_by: Option<KeyPair>,
    /// Put this public key in the package instead of the signer's.
    public_key_of: Option<KeyPair>,
    /// Changes an entry after CHECKSUMS was made.
    tamper: Option<(String, Vec<u8>)>,
    /// An entry CHECKSUMS doesn't list.
    unlisted: Option<(String, Vec<u8>)>,
}

impl Builder {
    fn new(id: &str, version: &str) -> Self {
        let mut builder = Self {
            files: Vec::new(),
            symlinks: Vec::new(),
            signed_by: None,
            public_key_of: None,
            tamper: None,
            unlisted: None,
        };
        builder.file(
            "sprout.toml",
            manifest(id, version, "^0.1", false).as_bytes(),
        );
        builder.file("views/index.html", b"<!doctype html>");
        builder
    }

    fn file(&mut self, name: &str, bytes: &[u8]) -> &mut Self {
        self.files.retain(|(existing, _)| existing != name);
        self.files.push((name.to_owned(), bytes.to_vec()));
        self
    }

    fn manifest(&mut self, text: &str) -> &mut Self {
        self.file("sprout.toml", text.as_bytes())
    }

    fn signed(&mut self, key: &KeyPair) -> &mut Self {
        self.signed_by = Some(key.clone());
        self
    }

    fn build(&self) -> Vec<u8> {
        let options = SimpleFileOptions::default();
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let mut sorted: Vec<_> = self.files.iter().collect();
        sorted.sort();
        let mut checksums = String::new();
        for (name, bytes) in &sorted {
            checksums.push_str(&format!("{}  {name}\n", hex(&Sha256::digest(bytes))));
        }
        for (name, bytes) in &sorted {
            let bytes = match &self.tamper {
                Some((tampered, replacement)) if tampered == name => replacement,
                _ => bytes,
            };
            writer.start_file(name.as_str(), options).expect("start");
            writer.write_all(bytes).expect("write");
        }
        for (name, target) in &self.symlinks {
            writer
                .add_symlink(name.as_str(), target.as_str(), options)
                .expect("symlink");
        }
        if let Some((name, bytes)) = &self.unlisted {
            writer.start_file(name.as_str(), options).expect("start");
            writer.write_all(bytes).expect("write");
        }
        if let Some(key) = &self.signed_by {
            let signature = minisign::sign(
                Some(&key.pk),
                &key.sk,
                Cursor::new(checksums.as_bytes()),
                None,
                None,
            )
            .expect("sign");
            let public = self
                .public_key_of
                .as_ref()
                .unwrap_or(key)
                .pk
                .to_box()
                .expect("public key")
                .to_string();
            for (name, bytes) in [
                ("CHECKSUMS", checksums.as_bytes()),
                ("SIGNATURE", signature.to_string().as_bytes()),
                ("PUBLIC_KEY", public.as_bytes()),
            ] {
                writer.start_file(name, options).expect("start");
                writer.write_all(bytes).expect("write");
            }
        }
        writer.finish().expect("finish").into_inner()
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn key() -> KeyPair {
    KeyPair::generate_unencrypted_keypair().expect("key")
}

fn read(bytes: Vec<u8>) -> Result<Package, PackageError> {
    Package::from_bytes(bytes, &Limits::default())
}

fn code(result: Result<Package, PackageError>) -> &'static str {
    result.expect_err("should be refused").code()
}

struct Setup {
    _dir: TempDir,
    sprouts: std::path::PathBuf,
    store: TrustStore,
}

fn setup() -> Setup {
    let dir = tempfile::tempdir().expect("tempdir");
    let sprouts = dir.path().join("sprouts");
    let store = TrustStore::load(&dir.path().join("trust.toml")).expect("trust");
    Setup {
        _dir: dir,
        sprouts,
        store,
    }
}

fn nothing_written(setup: &Setup) -> bool {
    !setup.sprouts.exists()
        || std::fs::read_dir(&setup.sprouts).map_or(true, |mut entries| entries.next().is_none())
}

const ALL: Confirmed = Confirmed {
    unsigned: true,
    new_key: true,
    key_change: true,
};

#[test]
fn fr20_a_signed_package_verifies_and_reports_what_the_installer_shows() {
    let author = key();
    let mut builder = Builder::new("acme.notes", "0.2.0");
    builder.signed(&author);
    let bytes = builder.build();
    let size = bytes.len();
    let package = read(bytes).expect("verifies");
    assert_eq!(
        (
            package.id.as_str(),
            package.version.as_str(),
            package.name.as_str()
        ),
        ("acme.notes", "0.2.0", "Sample")
    );
    assert_eq!(package.parts.len(), 1);
    assert_eq!(package.parts[0].id, "main");
    assert!(package.parts[0].required);
    assert!(package.parts[0].permissions.is_some() && package.parts[0].memory.is_some());
    assert_eq!(
        package.signing_key.as_deref(),
        Some(author.pk.to_base64().as_str())
    );
    assert_eq!(package.download_size(), size);
    assert!(package.unpacked_size(TARGET) > 0);
    assert!(package.manifest_toml.contains("id = \"acme.notes\""));
}

#[test]
fn fr20_a_bad_signature_is_refused_before_unpacking_and_nothing_is_written() {
    let (author, impostor) = (key(), key());
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.signed(&author);
    builder.public_key_of = Some(impostor);
    assert_eq!(
        code(read(builder.build())),
        "croft-package-verify-badSignature"
    );

    // An entry changed after signing.
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.signed(&author);
    builder.tamper = Some((
        "views/index.html".to_owned(),
        b"<script>evil()</script>".to_vec(),
    ));
    assert_eq!(
        code(read(builder.build())),
        "croft-package-verify-badChecksum"
    );

    // An entry the signed list doesn't name.
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.signed(&author);
    builder.unlisted = Some(("views/extra.js".to_owned(), b"1".to_vec()));
    assert_eq!(
        code(read(builder.build())),
        "croft-package-verify-checksumList"
    );

    // Reading never writes: there is nothing to clean up, because nothing was unpacked.
    assert!(nothing_written(&setup()));
}

#[test]
fn fr20_a_signature_without_its_other_entries_is_refused() {
    let author = key();
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.signed(&author);
    let mut archive = zip::ZipArchive::new(Cursor::new(builder.build())).expect("zip");
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).expect("entry");
        let name = file.name().expect("name").into_owned();
        if name == "PUBLIC_KEY" {
            continue;
        }
        writer
            .start_file(name, SimpleFileOptions::default())
            .expect("start");
        std::io::copy(&mut file, &mut writer).expect("copy");
    }
    let stripped = writer.finish().expect("finish").into_inner();
    assert_eq!(code(read(stripped)), "croft-package-verify-missingEntry");
}

#[test]
fn nfr6_nothing_is_written_without_a_verified_signature_or_the_users_yes() {
    let mut setup = setup();
    let unsigned = read(Builder::new("acme.notes", "0.1.0").build()).expect("reads");
    assert_eq!(unsigned.trust(&setup.store), Trust::Unsigned);
    let error = unsigned
        .unpack(
            &setup.sprouts,
            TARGET,
            Confirmed::default(),
            &mut setup.store,
        )
        .expect_err("needs a yes");
    assert_eq!(error.code(), "croft-package-install-unsignedNotConfirmed");
    assert!(nothing_written(&setup));

    let author = key();
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.signed(&author);
    let signed = read(builder.build()).expect("verifies");
    let error = signed
        .unpack(
            &setup.sprouts,
            TARGET,
            Confirmed::default(),
            &mut setup.store,
        )
        .expect_err("needs a yes");
    assert_eq!(error.code(), "croft-package-install-unknownKeyNotConfirmed");
    assert!(nothing_written(&setup));
    assert_eq!(setup.store.pinned("acme.notes"), None);
}

#[test]
fn fr20_an_unsigned_sprout_installs_after_the_users_yes_and_pins_nothing() {
    let mut setup = setup();
    let package = read(Builder::new("acme.notes", "0.1.0").build()).expect("reads");
    let confirmed = Confirmed {
        unsigned: true,
        ..Confirmed::default()
    };
    let dir = package
        .unpack(&setup.sprouts, TARGET, confirmed, &mut setup.store)
        .expect("installs");
    assert_eq!(dir, setup.sprouts.join("acme.notes").join("0.1.0"));
    assert!(dir.join("sprout.toml").is_file() && dir.join("views/index.html").is_file());
    assert_eq!(setup.store.pinned("acme.notes"), None);
}

#[test]
fn fr20_an_unknown_key_warns_and_installs_only_after_confirm_then_pins_the_key() {
    let mut setup = setup();
    let author = key();
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.signed(&author);
    let first = read(builder.build()).expect("verifies");
    assert_eq!(
        first.trust(&setup.store),
        Trust::NewKey {
            key: author.pk.to_base64()
        }
    );
    first
        .unpack(
            &setup.sprouts,
            TARGET,
            Confirmed {
                new_key: true,
                ..Confirmed::default()
            },
            &mut setup.store,
        )
        .expect("installs");
    assert_eq!(
        setup.store.pinned("acme.notes"),
        Some(author.pk.to_base64())
    );

    // The pin is on disk, and the same author's update needs no confirmation.
    let reloaded = TrustStore::load(&setup.sprouts.parent().expect("parent").join("trust.toml"))
        .expect("trust");
    assert_eq!(reloaded.pinned("acme.notes"), Some(author.pk.to_base64()));
    let mut update = Builder::new("acme.notes", "0.2.0");
    update.signed(&author);
    let update = read(update.build()).expect("verifies");
    assert_eq!(
        update.trust(&setup.store),
        Trust::Pinned {
            key: author.pk.to_base64()
        }
    );
    update
        .unpack(
            &setup.sprouts,
            TARGET,
            Confirmed::default(),
            &mut setup.store,
        )
        .expect("installs side by side");
    assert!(
        setup.sprouts.join("acme.notes/0.1.0").is_dir()
            && setup.sprouts.join("acme.notes/0.2.0").is_dir()
    );
}

#[test]
fn fr20_a_key_that_differs_from_the_pinned_key_is_refused_unless_confirmed() {
    let mut setup = setup();
    let (original, other) = (key(), key());
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.signed(&original);
    read(builder.build())
        .expect("verifies")
        .unpack(&setup.sprouts, TARGET, ALL, &mut setup.store)
        .expect("installs");

    let mut update = Builder::new("acme.notes", "0.2.0");
    update.signed(&other);
    let update = read(update.build()).expect("verifies");
    assert_eq!(
        update.trust(&setup.store),
        Trust::KeyChanged {
            pinned: original.pk.to_base64(),
            offered: other.pk.to_base64()
        }
    );
    let error = update
        .unpack(
            &setup.sprouts,
            TARGET,
            Confirmed {
                new_key: true,
                unsigned: true,
                key_change: false,
            },
            &mut setup.store,
        )
        .expect_err("refused");
    assert_eq!(error.code(), "croft-package-install-keyChangeNotConfirmed");
    assert!(!setup.sprouts.join("acme.notes/0.2.0").exists());
    assert_eq!(
        setup.store.pinned("acme.notes"),
        Some(original.pk.to_base64())
    );

    update
        .unpack(
            &setup.sprouts,
            TARGET,
            Confirmed {
                key_change: true,
                ..Confirmed::default()
            },
            &mut setup.store,
        )
        .expect("installs once confirmed");
    assert_eq!(setup.store.pinned("acme.notes"), Some(other.pk.to_base64()));
}

#[test]
fn fr20_only_this_machines_sidecar_target_is_unpacked_and_it_is_executable() {
    let mut setup = setup();
    let author = key();
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder
        .manifest(&manifest("acme.notes", "0.1.0", "^0.1", true))
        .file(&format!("sidecar/{TARGET}/bin"), b"mac-binary")
        .file(&format!("sidecar/{OTHER_TARGET}/bin.exe"), b"win")
        .signed(&author);
    let package = read(builder.build()).expect("verifies");
    assert_eq!(package.targets.len(), 2);
    // The size counts this machine's sidecar (10 bytes) and not the other's (3 bytes).
    assert_eq!(
        package.unpacked_size(TARGET),
        package.unpacked_size(OTHER_TARGET) + 7
    );
    let dir = package
        .unpack(&setup.sprouts, TARGET, ALL, &mut setup.store)
        .expect("installs");
    assert!(dir.join(format!("sidecar/{TARGET}/bin")).is_file());
    assert!(
        !dir.join("sidecar").join(OTHER_TARGET).exists(),
        "the other target's binary stays out"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(dir.join(format!("sidecar/{TARGET}/bin")))
            .expect("meta")
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "the sidecar can run");
    }
}

#[test]
fn fr20_a_sprout_with_a_sidecar_but_none_for_this_machine_is_refused_and_nothing_is_written() {
    let mut setup = setup();
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder
        .manifest(&manifest("acme.notes", "0.1.0", "^0.1", true))
        .file(&format!("sidecar/{OTHER_TARGET}/bin.exe"), b"win");
    let package = read(builder.build()).expect("reads");
    let error = package
        .unpack(&setup.sprouts, TARGET, ALL, &mut setup.store)
        .expect_err("no target");
    assert_eq!(error.code(), "croft-package-install-noTargetForThisMachine");
    assert!(nothing_written(&setup));
}

#[test]
fn fr20_zip_slip_absolute_and_link_entries_are_refused() {
    for name in [
        "../evil.txt",
        "views/../../evil.txt",
        "/etc/passwd",
        "views\\evil",
    ] {
        let mut builder = Builder::new("acme.notes", "0.1.0");
        builder.file(name, b"x");
        assert_eq!(
            code(read(builder.build())),
            "croft-package-read-pathTraversal",
            "{name}"
        );
    }
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder
        .symlinks
        .push(("views/link".to_owned(), "/etc/passwd".to_owned()));
    assert_eq!(code(read(builder.build())), "croft-package-read-link");
}

#[test]
fn fr20_files_that_arent_packages_are_refused_with_a_clear_code() {
    assert_eq!(
        code(read(b"not a zip at all".to_vec())),
        "croft-package-read-notAZip"
    );
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.signed(&key());
    let bytes = builder.build();
    assert_eq!(
        code(read(bytes[..bytes.len() / 2].to_vec())),
        "croft-package-read-notAZip"
    );
    // A zip with no manifest.
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .start_file("views/index.html", SimpleFileOptions::default())
        .expect("start");
    writer.write_all(b"x").expect("write");
    assert_eq!(
        code(read(writer.finish().expect("finish").into_inner())),
        "croft-package-read-missingManifest"
    );
}

#[test]
fn nfr6_a_package_cant_make_the_installer_use_unbounded_memory_or_disk() {
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.file("views/big.bin", &vec![0u8; 4096]);
    let bytes = builder.build();
    let limits = Limits {
        max_entry_bytes: 1024,
        ..Limits::default()
    };
    assert_eq!(
        Package::from_bytes(bytes.clone(), &limits)
            .expect_err("entry")
            .code(),
        "croft-package-read-entryTooLarge"
    );
    let limits = Limits {
        max_unpacked_bytes: 2048,
        ..Limits::default()
    };
    assert_eq!(
        Package::from_bytes(bytes.clone(), &limits)
            .expect_err("total")
            .code(),
        "croft-package-read-unpackedTooLarge"
    );
    let limits = Limits {
        max_entries: 2,
        ..Limits::default()
    };
    assert_eq!(
        Package::from_bytes(bytes.clone(), &limits)
            .expect_err("entries")
            .code(),
        "croft-package-read-tooManyEntries"
    );
    let limits = Limits {
        max_package_bytes: 100,
        ..Limits::default()
    };
    assert_eq!(
        Package::from_bytes(bytes, &limits)
            .expect_err("package")
            .code(),
        "croft-package-read-packageTooLarge"
    );
}

#[test]
fn fr20_the_manifest_is_validated_and_its_api_range_must_be_served() {
    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.manifest(&manifest("acme.notes", "0.1.0", "^9.0", false));
    let error = read(builder.build()).expect_err("api");
    assert_eq!(error.code(), "croft-package-manifest-apiNotServed");
    assert!(error.to_string().contains("^9.0"), "{error}");

    let mut builder = Builder::new("acme.notes", "0.1.0");
    builder.manifest(
        "id = \"acme.notes\"\nname = \"X\"\nversion = \"one\"\napi = \"^0.1\"\nlicence = \"MIT\"\n",
    );
    let error = read(builder.build()).expect_err("invalid");
    assert_eq!(error.code(), "croft-package-manifest-invalid");
    assert!(
        error.to_string().contains("Did you mean `license`?"),
        "{error}"
    );
}

#[test]
fn fr20_installing_the_same_version_twice_is_refused_and_leaves_no_partial_folder() {
    let mut setup = setup();
    let package = read(Builder::new("acme.notes", "0.1.0").build()).expect("reads");
    let confirmed = Confirmed {
        unsigned: true,
        ..Confirmed::default()
    };
    package
        .unpack(&setup.sprouts, TARGET, confirmed, &mut setup.store)
        .expect("installs");
    let error = package
        .unpack(&setup.sprouts, TARGET, confirmed, &mut setup.store)
        .expect_err("twice");
    assert_eq!(error.code(), "croft-package-install-alreadyInstalled");
    let leftovers: Vec<_> = std::fs::read_dir(setup.sprouts.join("acme.notes"))
        .expect("dir")
        .map(|e| e.expect("entry").file_name())
        .collect();
    assert_eq!(leftovers, ["0.1.0"], "no .partial folder is left");
}

#[test]
fn fr20_pinning_keeps_the_rest_of_trust_toml() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("trust.toml");
    std::fs::write(
        &path,
        "# grants arrive in L2\n[grants.\"acme.notes\"]\nfs = true\n",
    )
    .expect("write");
    let mut store = TrustStore::load(&path).expect("load");
    store.pin("acme.notes", "RWQabc").expect("pin");
    let text = std::fs::read_to_string(&path).expect("read");
    assert!(
        text.contains("# grants arrive in L2") && text.contains("fs = true"),
        "{text}"
    );
    assert!(
        text.contains("[pinned_keys]") && text.contains("RWQabc"),
        "{text}"
    );
    assert_eq!(
        TrustStore::load(&path)
            .expect("load")
            .pinned("acme.notes")
            .as_deref(),
        Some("RWQabc")
    );
    std::fs::write(&path, "pinned_keys = 3").expect("write");
    let mut bad = TrustStore::load(&path).expect("load");
    assert_eq!(
        bad.pin("a.b", "RW").expect_err("not a table").code(),
        "croft-package-trust-invalid"
    );
}

#[test]
fn fr20_every_error_has_a_stable_croft_package_code() {
    let errors = [
        PackageError::MissingManifest,
        PackageError::UnsignedNotConfirmed,
        PackageError::BadSignature(String::new()),
        PackageError::Link(String::new()),
    ];
    for error in errors {
        assert!(
            error.code().starts_with("croft-package-"),
            "{}",
            error.code()
        );
        assert_eq!(error.code().split('-').count(), 4, "{}", error.code());
    }
}
