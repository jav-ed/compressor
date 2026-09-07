#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use std::fmt::Write as FmtWrite;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

use crate::log_Styles;

// Shared result shape from per-file compressors so we can aggregate sizes and skips uniformly.
pub struct compression_Result {
    pub output_Path: PathBuf,
    pub input_Bytes: u64,
    pub output_Bytes: u64,
}

// Aggregated metrics across all codecs. Values are atomic to keep updates cheap and safe from
// parallel contexts; we still mostly aggregate in main for clarity.
pub struct compression_Metrics {
    pub total_Input_Bytes: AtomicU64,
    pub total_Output_Bytes_Brotli: AtomicU64,
    pub total_Output_Bytes_Gzip: AtomicU64,
    pub total_Output_Bytes_Zstd: AtomicU64,

    pub brotli_File_Count: AtomicUsize,
    pub gzip_File_Count: AtomicUsize,
    pub zstd_File_Count: AtomicUsize,

    pub brotli_Duration_Ms: AtomicU64,
    pub gzip_Duration_Ms: AtomicU64,
    pub zstd_Duration_Ms: AtomicU64,

    pub start_Time: Instant,
    pub end_Time: AtomicU64, // monotonic millis since start_Time
}

impl compression_Metrics {
    pub fn new() -> Self {
        let start = Instant::now();
        Self {
            total_Input_Bytes: AtomicU64::new(0),
            total_Output_Bytes_Brotli: AtomicU64::new(0),
            total_Output_Bytes_Gzip: AtomicU64::new(0),
            total_Output_Bytes_Zstd: AtomicU64::new(0),

            brotli_File_Count: AtomicUsize::new(0),
            gzip_File_Count: AtomicUsize::new(0),
            zstd_File_Count: AtomicUsize::new(0),

            brotli_Duration_Ms: AtomicU64::new(0),
            gzip_Duration_Ms: AtomicU64::new(0),
            zstd_Duration_Ms: AtomicU64::new(0),

            start_Time: start,
            end_Time: AtomicU64::new(0),
        }
    }

    // Record the total uncompressed bytes once, based on the discovered files.
    pub fn set_total_input_bytes(&self, bytes: u64) {
        self.total_Input_Bytes.store(bytes, Ordering::Relaxed);
    }

    pub fn record_brotli(&self, input: u64, output: u64, duration_ms: Option<u64>) {
        if input > 0 && output > 0 {
            self.total_Output_Bytes_Brotli
                .fetch_add(output, Ordering::Relaxed);
            self.brotli_File_Count.fetch_add(1, Ordering::Relaxed);
        }
        if let Some(dur) = duration_ms {
            self.brotli_Duration_Ms.store(dur, Ordering::Relaxed);
        }
    }

    pub fn record_gzip(&self, input: u64, output: u64, duration_ms: Option<u64>) {
        if input > 0 && output > 0 {
            self.total_Output_Bytes_Gzip
                .fetch_add(output, Ordering::Relaxed);
            self.gzip_File_Count.fetch_add(1, Ordering::Relaxed);
        }
        if let Some(dur) = duration_ms {
            self.gzip_Duration_Ms.store(dur, Ordering::Relaxed);
        }
    }

    pub fn record_zstd(&self, input: u64, output: u64, duration_ms: Option<u64>) {
        if input > 0 && output > 0 {
            self.total_Output_Bytes_Zstd
                .fetch_add(output, Ordering::Relaxed);
            self.zstd_File_Count.fetch_add(1, Ordering::Relaxed);
        }
        if let Some(dur) = duration_ms {
            self.zstd_Duration_Ms.store(dur, Ordering::Relaxed);
        }
    }

    pub fn finish_now(&self) {
        let elapsed = self.start_Time.elapsed();
        self.end_Time
            .store(elapsed.as_millis() as u64, Ordering::Relaxed);
    }

    pub fn summary(&self) -> String {
        let total_input = self.total_Input_Bytes.load(Ordering::Relaxed);
        let brotli_out = self.total_Output_Bytes_Brotli.load(Ordering::Relaxed);
        let gzip_out = self.total_Output_Bytes_Gzip.load(Ordering::Relaxed);
        let zstd_out = self.total_Output_Bytes_Zstd.load(Ordering::Relaxed);

        let brotli_ratio = ratio(total_input, brotli_out);
        let gzip_ratio = ratio(total_input, gzip_out);
        let zstd_ratio = ratio(total_input, zstd_out);

        let total_ms = self.end_Time.load(Ordering::Relaxed);
        let brotli_ms = self.brotli_Duration_Ms.load(Ordering::Relaxed);
        let gzip_ms = self.gzip_Duration_Ms.load(Ordering::Relaxed);
        let zstd_ms = self.zstd_Duration_Ms.load(Ordering::Relaxed);

        let mut output = String::new();
        let separator = "────────────────────────────────────────";
        let _ = writeln!(&mut output, "{}", separator);
        let _ = writeln!(
            &mut output,
            "{}",
            log_Styles::style_Header("Compression Summary")
        );
        let _ = writeln!(&mut output, "{}", separator);
        let _ = writeln!(
            &mut output,
            "{:<25} {}",
            log_Styles::style_Metric_Label("Total input bytes:"),
            log_Styles::style_Metric_Number(&format_number(total_input))
        );
        let _ = writeln!(
            &mut output,
            "{:<25} {}   (ratio {})",
            log_Styles::style_Metric_Label("Brotli output bytes:"),
            log_Styles::style_Metric_Number(&format_number(brotli_out)),
            brotli_ratio
        );
        let _ = writeln!(
            &mut output,
            "{:<25} {}   (ratio {})",
            log_Styles::style_Metric_Label("Gzip output bytes:"),
            log_Styles::style_Metric_Number(&format_number(gzip_out)),
            gzip_ratio
        );
        let _ = writeln!(
            &mut output,
            "{:<25} {}   (ratio {})",
            log_Styles::style_Metric_Label("Zstd output bytes:"),
            log_Styles::style_Metric_Number(&format_number(zstd_out)),
            zstd_ratio
        );
        let _ = writeln!(&mut output);
        let _ = writeln!(
            &mut output,
            "{}",
            log_Styles::style_Metric_Label("Sidecars produced (compressed or restored):")
        );
        let _ = writeln!(
            &mut output,
            "  {:<6} {}",
            log_Styles::style_Metric_Label("Brotli:"),
            log_Styles::style_Metric_Number(
                &self.brotli_File_Count.load(Ordering::Relaxed).to_string()
            )
        );
        let _ = writeln!(
            &mut output,
            "  {:<6} {}",
            log_Styles::style_Metric_Label("Gzip:"),
            log_Styles::style_Metric_Number(
                &self.gzip_File_Count.load(Ordering::Relaxed).to_string()
            )
        );
        let _ = writeln!(
            &mut output,
            "  {:<6} {}",
            log_Styles::style_Metric_Label("Zstd:"),
            log_Styles::style_Metric_Number(
                &self.zstd_File_Count.load(Ordering::Relaxed).to_string()
            )
        );
        let _ = writeln!(&mut output);
        let _ = writeln!(
            &mut output,
            "{}",
            log_Styles::style_Metric_Label("Codec phase time (compression or cache restore):")
        );
        let _ = writeln!(
            &mut output,
            "  {:<6} {} ms",
            log_Styles::style_Metric_Label("Brotli:"),
            log_Styles::style_Metric_Number(&brotli_ms.to_string())
        );
        let _ = writeln!(
            &mut output,
            "  {:<6} {} ms",
            log_Styles::style_Metric_Label("Gzip:"),
            log_Styles::style_Metric_Number(&gzip_ms.to_string())
        );
        let _ = writeln!(
            &mut output,
            "  {:<6} {} ms",
            log_Styles::style_Metric_Label("Zstd:"),
            log_Styles::style_Metric_Number(&zstd_ms.to_string())
        );
        let _ = writeln!(&mut output);
        let _ = writeln!(
            &mut output,
            "{:<8} {} ms",
            log_Styles::style_Metric_Label("Total:"),
            log_Styles::style_Metric_Number(&total_ms.to_string())
        );
        let _ = writeln!(&mut output, "{}", separator);
        output
    }
}

fn ratio(input: u64, output: u64) -> String {
    if input == 0 || output == 0 {
        return "n/a".to_string();
    }
    let ratio_val = input as f64 / output as f64;
    format!("{ratio_val:.2}:1")
}

fn format_number(value: u64) -> String {
    let s = value.to_string();
    let mut out = String::new();
    let mut count = 0;
    for ch in s.chars().rev() {
        if count != 0 && count % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
        count += 1;
    }
    out.chars().rev().collect()
}
