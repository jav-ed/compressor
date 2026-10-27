#![allow(non_snake_case)]

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

pub struct artifact_Report {
    destination: PathBuf,
    inputs: Vec<(PathBuf, Value)>,
}

fn identity(path: &Path) -> Result<Value, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| format!("Cannot inspect {}: {error}", path.display()))?;
    if !metadata.file_type().is_file() { return Err(format!("Artifact is not a regular file: {}", path.display())); }
    let mut input = File::open(path).map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let mut digest = Sha256::new();
    let mut buffer = [0u8; 65536];
    let mut size = 0u64;
    loop {
        let count = input.read(&mut buffer).map_err(|error| format!("Cannot hash {}: {error}", path.display()))?;
        if count == 0 { break; }
        size += count as u64; digest.update(&buffer[..count]);
    }
    if size != metadata.len() { return Err(format!("Artifact changed while hashing: {}", path.display())); }
    Ok(json!({"bytes": size, "sha256": format!("{:x}", digest.finalize())}))
}

impl artifact_Report {
    pub fn capture(root: &Path, files: &[PathBuf], destination: PathBuf) -> Result<Self, String> {
        if destination.exists() { return Err(format!("Report already exists; use a fresh path: {}", destination.display())); }
        let mut inputs = Vec::new();
        for path in files {
            let name = path.strip_prefix(root).map_err(|error| format!("Input lies outside the selected root: {error}"))?
                .to_str().ok_or_else(|| format!("Input name is not UTF-8: {}", path.display()))?;
            let mut row = identity(path)?;
            row["path"] = json!(name);
            inputs.push((path.clone(), row));
        }
        Ok(Self { destination, inputs })
    }

    pub fn finish(self, root: &Path, codecs: &[(&str, &str)], settings: Value) -> Result<(), String> {
        let mut files = Vec::new();
        for (path, before) in self.inputs {
            let after = identity(&path)?;
            if before["bytes"] != after["bytes"] || before["sha256"] != after["sha256"] {
                return Err(format!("Input changed during compression: {}", path.display()));
            }
            let mut outputs = Vec::new();
            for (codec, suffix) in codecs {
                let mut name = path.as_os_str().to_os_string(); name.push(format!(".{suffix}"));
                let output = PathBuf::from(name);
                let mut row = identity(&output)?;
                row["path"] = json!(output.strip_prefix(root).map_err(|error| error.to_string())?.to_str().ok_or("Output name is not UTF-8")?);
                row["codec"] = json!(codec);
                outputs.push(row);
            }
            files.push(json!({"input": before, "outputs": outputs}));
        }
        let output = OpenOptions::new().write(true).create_new(true).open(&self.destination)
            .map_err(|error| format!("Cannot create new report {}: {error}", self.destination.display()))?;
        serde_json::to_writer_pretty(&output, &json!({"schema": 1, "complete": true, "settings": settings, "files": files}))
            .map_err(|error| format!("Cannot write report: {error}"))?;
        output.sync_all().map_err(|error| format!("Cannot sync report: {error}"))?;
        Ok(())
    }
}
