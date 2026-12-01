use std::collections::HashSet;

use crate::configuration::Table;
use crate::craft::plugin::{clock, control, log, types::PluginError};
use crate::export_step;
use crate::{call, check_cancelled, Options};
use serde_json::{json, Value};

pub(crate) fn run(options: &Options) -> Result<Value, PluginError> {
    let started = clock::now();
    let table = Table::read()?;
    let original = table.original()?;
    let rows = table.select(options)?;
    let document = call(
        "document.inspect",
        &json!({"bodies":false,"timeline":false,"measure":false}),
    )?;
    let name = document["name"].as_str().unwrap_or_default();

    let count = rows.len();
    let mut reserved = HashSet::new();
    let stems: Vec<_> = rows
        .iter()
        .map(|row| export_step::output_stem(name, &row.name))
        .collect();
    for stem in &stems {
        let candidate = export_step::available_filename(stem, &reserved)?;
        reserved.insert(candidate.to_lowercase());
    }

    for (index, row) in rows.iter().enumerate() {
        check_cancelled()?;
        report(index, index, count, "Checking", &row.name);
        row.activate()?;
        row.validate_bodies()?;
    }

    reserved.clear();
    let mut outputs = Vec::with_capacity(count);
    for (index, (row, stem)) in rows.iter().zip(stems).enumerate() {
        check_cancelled()?;
        report(count + index, index, count, "Exporting", &row.name);
        row.activate()?;
        check_cancelled()?;
        let filename = export_step::available_filename(&stem, &reserved)?;
        log::log(
            log::Level::Info,
            &format!("Exporting {} as {filename}", row.name),
        );
        let artifact = export_step::export(filename.clone()).inspect_err(|error| {
            log::log(log::Level::Error, &format!(
                "Stopped at configuration {} ({filename}). {} earlier STEP file(s) were written. {error:?}",
                row.name, outputs.len(),
            ));
        })?;
        reserved.insert(artifact.filename.to_lowercase());
        outputs.push(artifact);
    }

    control::progress(0.99, "Restoring original configuration");
    table.restore(original)?;
    check_cancelled()?;
    let ended = clock::now();
    let elapsed = ended.checked_sub(started).filter(|_| started != 0);
    let warnings: Vec<_> = outputs
        .iter()
        .filter(|artifact| artifact.verification == "host_reported_size")
        .map(|artifact| {
            format!(
                "{}: verified using the byte count reported by SolidCraft",
                artifact.filename
            )
        })
        .collect();
    control::progress(1.0, "STEP export complete");
    Ok(json!({
        "format": "STEP",
        "selected_configurations": count,
        "exported_configurations": outputs.len(),
        "outputs": outputs,
        "warnings": warnings,
        "elapsed_seconds": elapsed,
        "restored_configuration": original.name
    }))
}

fn report(completed_steps: usize, index: usize, total: usize, stage: &str, name: &str) {
    control::progress(
        completed_steps as f32 / (2.0 * total as f32),
        &format!("{stage} {name} ({}/{total})", index + 1),
    );
}
