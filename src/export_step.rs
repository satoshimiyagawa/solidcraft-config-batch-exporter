use std::collections::HashSet;

use crate::craft::plugin::{files, types::PluginError};
use crate::{call, check_cancelled, invalid};
use serde::Serialize;
use serde_json::json;

const GRANT: &str = "exports";
const MAX_STEP_READBACK_BYTES: u64 = 1_048_576;

#[derive(Serialize)]
pub(crate) struct Artifact {
    pub(crate) filename: String,
    pub(crate) bytes: u64,
    pub(crate) verification: &'static str,
}

pub(crate) fn output_stem(design: &str, configuration: &str) -> String {
    let stem = format!(
        "{}_{}",
        filename_part(design, "Design"),
        filename_part(configuration, "Configuration")
    );
    let basename = stem
        .split('.')
        .next()
        .unwrap_or(&stem)
        .trim_end()
        .to_ascii_uppercase();
    let reserved = matches!(
        basename.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        basename.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    });
    if reserved {
        format!("_{stem}")
    } else {
        stem
    }
}

fn filename_part(input: &str, fallback: &str) -> String {
    let cleaned: String = input
        .chars()
        .take(36)
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let name = cleaned.trim_matches([' ', '.']);
    if name.is_empty() {
        fallback.to_owned()
    } else {
        name.to_owned()
    }
}

pub(crate) fn available_filename(
    stem: &str,
    reserved: &HashSet<String>,
) -> Result<String, PluginError> {
    for number in 0..=999 {
        check_cancelled()?;
        let candidate = if number == 0 {
            format!("{stem}.step")
        } else {
            format!("{stem}({number}).step")
        };
        if reserved.contains(&candidate.to_lowercase()) {
            continue;
        }
        match files::read_file(GRANT, &candidate) {
            Ok(_) => continue,
            Err(PluginError::InvalidInput(failure))
                if failure.field == "path" && failure.reason == "no such file" =>
            {
                return Ok(candidate)
            }
            Err(error) => return Err(error),
        }
    }
    Err(invalid(
        "path",
        format!("No unused STEP filename for {stem}"),
    ))
}

pub(crate) fn export(filename: String) -> Result<Artifact, PluginError> {
    let reply = call(
        "file.export",
        &json!({"path": format!("grant:{GRANT}/{filename}"), "format":"step"}),
    )?;
    let bytes = reply["bytes"]
        .as_u64()
        .filter(|bytes| *bytes > 0)
        .ok_or_else(|| {
            invalid(
                "export",
                format!("SolidCraft returned no STEP byte count for {filename}"),
            )
        })?;
    if !reply["format"]
        .as_str()
        .is_some_and(|format| format.eq_ignore_ascii_case("step"))
    {
        return Err(invalid(
            "export",
            format!("SolidCraft returned an unexpected format for {filename}"),
        ));
    }
    check_cancelled()?;
    let verification = if bytes <= MAX_STEP_READBACK_BYTES {
        let data = files::read_file(GRANT, &filename)?;
        if data.len() as u64 != bytes || !data.starts_with(b"ISO-10303-21;") {
            return Err(invalid(
                "export",
                format!("STEP header or byte count could not be verified for {filename}"),
            ));
        }
        "header_and_size"
    } else {
        "host_reported_size"
    };
    Ok(Artifact {
        filename,
        bytes,
        verification,
    })
}
