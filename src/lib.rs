wit_bindgen::generate!({ path: "wit", world: "panel-plugin" });

mod batch;
mod configuration;
mod export_step;
mod panel;

use craft::plugin::types::{FieldFailure, PluginError};
use craft::plugin::{commands, control, log};
use exports::craft::plugin::entry::Guest;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    #[serde(default)]
    scope: Scope,
    #[serde(default)]
    configurations: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Scope {
    #[default]
    All,
    Selected,
}

struct Plugin;

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let options = match entry.as_str() {
            "open-configurations" | "refresh-configurations" => return panel::refresh(),
            "export-selected" => panel::selection(&params)?,
            "export-all" => Options {
                scope: Scope::All,
                configurations: String::new(),
            },
            "export" => parse(&params, "params")?,
            _ => return Err(invalid("entry", "Unknown batch export command")),
        };
        let result = batch::run(&options);
        if let Err(error) = &result {
            log::log(log::Level::Error, &format!("Batch stopped: {error:?}"));
        }
        result.map(|output| output.to_string())
    }
}

fn call(command: &str, args: &Value) -> Result<Value, PluginError> {
    parse(&commands::run(command, &args.to_string())?, command)
}

fn parse<T: serde::de::DeserializeOwned>(json: &str, field: &str) -> Result<T, PluginError> {
    serde_json::from_str(json).map_err(|error| invalid(field, error.to_string()))
}

fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.into(),
    })
}

fn check_cancelled() -> Result<(), PluginError> {
    if control::cancelled() {
        return Err(PluginError::Cancelled);
    }
    Ok(())
}

export!(Plugin);
