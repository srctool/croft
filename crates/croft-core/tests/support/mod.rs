// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! Builds `.sprout` packages for tests, the way `sprout pack` and `sign` will (L8-1): the zip, the
//! checksums, and a minisign signature from a throwaway key. No secret is ever committed.

#![allow(dead_code)]

use std::io::{Cursor, Write};

use minisign::KeyPair;
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;

pub const TARGET: &str = "aarch64-apple-darwin";
pub const OTHER_TARGET: &str = "x86_64-pc-windows-msvc";

pub fn manifest(id: &str, version: &str, api: &str, sidecar: bool) -> String {
    let mut text = format!(
        "id = \"{id}\"\nname = \"Sample\"\nversion = \"{version}\"\napi = \"{api}\"\nlicense = \"MIT\"\n\n[[parts]]\nid = \"main\"\ntitle = \"Main\"\nrequired = true\nmemory = {{ views = \"40MB\" }}\npermissions = {{ fs = {{ read = [\"project\"] }} }}\n\n[[contributes.views]]\nid = \"main\"\npart = \"main\"\nentry = \"views/index.html\"\n"
    );
    if sidecar {
        text.push_str("\n[sidecar]\ncommand = \"sidecar/bin\"\n");
    }
    text
}

/// Builds `.sprout` bytes the way `sprout pack` and `sign` will.
pub struct Builder {
    pub files: Vec<(String, Vec<u8>)>,
    pub symlinks: Vec<(String, String)>,
    pub signed_by: Option<KeyPair>,
    /// Put this public key in the package instead of the signer's.
    pub public_key_of: Option<KeyPair>,
    /// Changes an entry after CHECKSUMS was made.
    pub tamper: Option<(String, Vec<u8>)>,
    /// An entry CHECKSUMS doesn't list.
    pub unlisted: Option<(String, Vec<u8>)>,
}

impl Builder {
    pub fn new(id: &str, version: &str) -> Self {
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

    pub fn file(&mut self, name: &str, bytes: &[u8]) -> &mut Self {
        self.files.retain(|(existing, _)| existing != name);
        self.files.push((name.to_owned(), bytes.to_vec()));
        self
    }

    pub fn manifest(&mut self, text: &str) -> &mut Self {
        self.file("sprout.toml", text.as_bytes())
    }

    pub fn signed(&mut self, key: &KeyPair) -> &mut Self {
        self.signed_by = Some(key.clone());
        self
    }

    pub fn build(&self) -> Vec<u8> {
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

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn key() -> KeyPair {
    KeyPair::generate_unencrypted_keypair().expect("key")
}
