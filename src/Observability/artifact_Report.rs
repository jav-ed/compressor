#![allow(non_snake_case)]

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::sidecar_Publication::publish_File;

pub struct artifact_Report {
    destination: PathBuf,
    inputs: Vec<(PathBuf, Value)>,
}

pub struct prepared_Report {
    destination: PathBuf,
    contents: Value,
}

fn report_Exists_Error(destination: &Path) -> String {
    format!(
        "Report already exists; use a fresh path: {}",
        destination.display()
    )
}

fn validate_Destination(destination: &Path) -> Result<(), String> {
    match fs::symlink_metadata(destination) {
        Ok(_) => return Err(report_Exists_Error(destination)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "Cannot inspect report destination {}: {error}",
                destination.display()
            ))
        }
    }

    // Path::file_name ignores trailing separators and ".", which a file destination cannot take.
    let b_Has_File_Name = destination.file_name().is_some_and(|name| {
        destination
            .as_os_str()
            .as_encoded_bytes()
            .ends_with(name.as_encoded_bytes())
    });
    if !b_Has_File_Name {
        return Err(format!(
            "Report destination must name a file: {}",
            destination.display()
        ));
    }

    let parent_Dir = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let metadata = fs::metadata(parent_Dir).map_err(|error| {
        format!(
            "Cannot inspect report directory {} for {}: {error}",
            parent_Dir.display(),
            destination.display()
        )
    })?;
    if !metadata.is_dir() {
        return Err(format!(
            "Report parent is not a directory: {}",
            parent_Dir.display()
        ));
    }
    Ok(())
}

fn identity(path: &Path) -> Result<Value, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("Cannot inspect {}: {error}", path.display()))?;
    if !metadata.file_type().is_file() {
        return Err(format!(
            "Artifact is not a regular file: {}",
            path.display()
        ));
    }
    let mut input =
        File::open(path).map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let mut digest = Sha256::new();
    let mut buffer = [0u8; 65536];
    let mut size = 0u64;
    loop {
        let count = input
            .read(&mut buffer)
            .map_err(|error| format!("Cannot hash {}: {error}", path.display()))?;
        if count == 0 {
            break;
        }
        size += count as u64;
        digest.update(&buffer[..count]);
    }
    if size != metadata.len() {
        return Err(format!(
            "Artifact changed while hashing: {}",
            path.display()
        ));
    }
    Ok(json!({"bytes": size, "sha256": format!("{:x}", digest.finalize())}))
}

impl artifact_Report {
    pub fn capture(root: &Path, files: &[PathBuf], destination: PathBuf) -> Result<Self, String> {
        validate_Destination(&destination)?;
        let mut inputs = Vec::new();
        for path in files {
            let name = path
                .strip_prefix(root)
                .map_err(|error| format!("Input lies outside the selected root: {error}"))?
                .to_str()
                .ok_or_else(|| format!("Input name is not UTF-8: {}", path.display()))?;
            let mut row = identity(path)?;
            row["path"] = json!(name);
            inputs.push((path.clone(), row));
        }
        Ok(Self {
            destination,
            inputs,
        })
    }

    pub fn prepare(
        self,
        root: &Path,
        codecs: &[(&str, &str)],
        settings: Value,
    ) -> Result<prepared_Report, String> {
        let mut files = Vec::new();
        for (path, before) in self.inputs {
            let after = identity(&path)?;
            if before["bytes"] != after["bytes"] || before["sha256"] != after["sha256"] {
                return Err(format!(
                    "Input changed during compression: {}",
                    path.display()
                ));
            }
            let mut outputs = Vec::new();
            for (codec, suffix) in codecs {
                let mut name = path.as_os_str().to_os_string();
                name.push(format!(".{suffix}"));
                let output = PathBuf::from(name);
                let mut row = identity(&output)?;
                row["path"] = json!(output
                    .strip_prefix(root)
                    .map_err(|error| error.to_string())?
                    .to_str()
                    .ok_or("Output name is not UTF-8")?);
                row["codec"] = json!(codec);
                outputs.push(row);
            }
            files.push(json!({"input": before, "outputs": outputs}));
        }
        Ok(prepared_Report {
            destination: self.destination,
            contents: json!({"schema": 1, "complete": true, "settings": settings, "files": files}),
        })
    }
}

impl prepared_Report {
    pub fn publish(self) -> Result<(), String> {
        publish_File(&self.destination, |output| {
            serde_json::to_writer_pretty(output, &self.contents).map_err(io::Error::from)
        })
        .map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists {
                return report_Exists_Error(&self.destination);
            }
            format!(
                "Cannot publish report {}: {error}",
                self.destination.display()
            )
        })
    }
}
