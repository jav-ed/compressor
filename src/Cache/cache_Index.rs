#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

// Task 13 cache index.
//
// `index.json` is metadata only: it maps (relative path under `--dir`) -> (codec -> artifact hash).
//
// Example key when invoked with `--dir dist`:
// - `index.html`
// - `assets/app.js`
//
// NOTE: Corrupt / unreadable index is recoverable (cache is an optimization):
// - warn loudly
// - treat as empty cache
// - rebuild during the run
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct cache_Index {
    #[serde(flatten)]
    pub entries: HashMap<String, HashMap<String, String>>,
}

impl cache_Index {
    pub fn load_Or_Empty(index_Path: &Path) -> Self {
        let bytes = match fs::read(index_Path) {
            Ok(val) => val,
            Err(error) => {
                if error.kind() == std::io::ErrorKind::NotFound {
                    return Self::default();
                }

                eprintln!(
                    "WARNING: Cache index is corrupt or unreadable.\nPath: {}\nReason: {}\nCache will be ignored and rebuilt.",
                    index_Path.display(),
                    error
                );
                return Self::default();
            }
        };

        match serde_json::from_slice::<cache_Index>(&bytes) {
            Ok(parsed) => parsed,
            Err(error) => {
                eprintln!(
                    "WARNING: Cache index is corrupt or unreadable.\nPath: {}\nReason: {}\nCache will be ignored and rebuilt.",
                    index_Path.display(),
                    error,
                );
                Self::default()
            }
        }
    }

    pub fn get(&self, relative_Path_Key: &str, codec_Name: &str) -> Option<&str> {
        self.entries
            .get(relative_Path_Key)
            .and_then(|codec_Map| codec_Map.get(codec_Name))
            .map(|val| val.as_str())
    }

    pub fn set(&mut self, relative_Path_Key: String, codec_Name: &str, hash: String) {
        // Codec-selective update:
        // Updating one codec must preserve other codec entries under the same relative key.
        self.entries
            .entry(relative_Path_Key)
            .or_default()
            .insert(codec_Name.to_string(), hash);
    }

    pub fn store_Atomic(&self, index_Path: &Path) -> Result<(), String> {
        // Atomic write is a build invariant:
        // a partially written index is acceptable (recoverable on next run),
        // but a failure to write at all should fail the build (because it indicates a broken environment).
        let parent = index_Path
            .parent()
            .ok_or_else(|| "Index path has no parent directory".to_string())?;
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "Failed to create cache directory {}: {error}",
                parent.display()
            )
        })?;

        let tmp_Path = index_Path.with_extension("json.tmp");
        // Deterministic output (diff-friendly):
        // Internally we use HashMaps for fast lookups/updates, but HashMap iteration order is not
        // stable, which makes `index.json` reorder on each write even when semantics are unchanged.
        //
        // To keep local diffs readable (single source of truth), we sort keys only at write time.
        // This preserves performance for the hot path while making the on-disk artifact stable.
        #[derive(Serialize)]
        struct sorted_Index_View {
            #[serde(flatten)]
            entries: BTreeMap<String, BTreeMap<String, String>>,
        }

        let mut sorted_Entries: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        for (relative_Path_Key, codec_Map) in &self.entries {
            let mut sorted_Codec_Map: BTreeMap<String, String> = BTreeMap::new();
            for (codec_Name, hash) in codec_Map {
                sorted_Codec_Map.insert(codec_Name.clone(), hash.clone());
            }
            sorted_Entries.insert(relative_Path_Key.clone(), sorted_Codec_Map);
        }

        let json = serde_json::to_vec_pretty(&sorted_Index_View {
            entries: sorted_Entries,
        })
        .map_err(|error| format!("Failed to serialize cache index: {error}"))?;

        let mut tmp_File = fs::File::create(&tmp_Path).map_err(|error| {
            format!(
                "Failed to create tmp index file {}: {error}",
                tmp_Path.display()
            )
        })?;
        tmp_File.write_all(&json).map_err(|error| {
            format!(
                "Failed to write tmp index file {}: {error}",
                tmp_Path.display()
            )
        })?;
        tmp_File.sync_all().map_err(|error| {
            format!(
                "Failed to sync tmp index file {}: {error}",
                tmp_Path.display()
            )
        })?;

        fs::rename(&tmp_Path, index_Path).map_err(|error| {
            format!(
                "Failed to replace index file {}: {error}",
                index_Path.display()
            )
        })?;
        Ok(())
    }
}
