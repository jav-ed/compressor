#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use std::path::Path;

use colored::*;

// Simple helpers to keep a consistent log look-and-feel across all codecs and summary blocks.
pub fn style_Header(text: &str) -> String {
    text.bold().underline().bright_blue().to_string()
}

pub fn style_Ok(text: &str) -> String {
    text.green().bold().to_string()
}

pub fn style_Skip(text: &str) -> String {
    text.yellow().to_string()
}

pub fn style_Fail(text: &str) -> String {
    text.red().bold().to_string()
}

pub fn style_Metric_Label(text: &str) -> String {
    text.bold().white().to_string()
}

pub fn style_Metric_Number(text: &str) -> String {
    text.bright_magenta().to_string()
}

pub fn format_File_Result(
    codec_Label: &str,
    status: &str,
    input: &Path,
    output: Option<&Path>,
    message: Option<&str>,
) -> String {
    let label = format!("[{}]", codec_Label).bright_cyan();
    let status_Styled = match status {
        "OK" => style_Ok("OK"),
        "SKIP" => style_Skip("SKIP"),
        "FAIL" => style_Fail("FAIL"),
        other => other.normal().to_string(),
    };

    let input_Str = input.display().to_string();

    if let Some(out) = output {
        let output_Str = out.display().to_string();
        format!(
            "{:<12} {:<6} {:<55} → {}",
            label, status_Styled, input_Str, output_Str
        )
    } else {
        let msg = message.unwrap_or("");
        format!(
            "{:<12} {:<6} {:<55} {}",
            label, status_Styled, input_Str, msg
        )
    }
}
