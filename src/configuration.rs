use std::collections::HashSet;

use crate::craft::plugin::types::PluginError;
use crate::{call, invalid, Options, Scope};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize, PartialEq)]
pub(crate) struct Row {
    pub(crate) id: u64,
    pub(crate) name: String,
    values: Value,
}

#[derive(Deserialize)]
pub(crate) struct Table {
    active: Option<String>,
    matches: bool,
    pub(crate) rows: Vec<Row>,
}

impl Table {
    pub(crate) fn read() -> Result<Self, PluginError> {
        serde_json::from_value(call("config.table", &json!({}))?)
            .map_err(|error| invalid("config.table", error.to_string()))
    }

    pub(crate) fn original(&self) -> Result<&Row, PluginError> {
        if self.rows.is_empty() {
            return Err(invalid("design", "This design has no configurations"));
        }
        let name = self
            .active
            .as_deref()
            .ok_or_else(|| invalid("design", "Activate a configuration before exporting"))?;
        if !self.matches {
            return Err(invalid(
                "design",
                "The design differs from its active configuration",
            ));
        }
        unique_row(
            self.rows.iter().filter(|row| row.name == name),
            "design",
            name,
        )
    }

    pub(crate) fn select(&self, options: &Options) -> Result<Vec<&Row>, PluginError> {
        if matches!(options.scope, Scope::All) {
            return Ok(self.rows.iter().collect());
        }

        let mut ids = HashSet::new();
        for token in options
            .configurations
            .split(['\n', '|'])
            .map(str::trim)
            .filter(|line| !line.is_empty())
        {
            let row = if let Some(id) = token.strip_prefix('#') {
                let id = id.parse::<u64>().map_err(|_| {
                    invalid(
                        "configurations",
                        format!("Invalid configuration ID: {token}"),
                    )
                })?;
                unique_row(
                    self.rows.iter().filter(|row| row.id == id),
                    "configurations",
                    token,
                )?
            } else {
                unique_row(
                    self.rows.iter().filter(|row| row.name == token),
                    "configurations",
                    token,
                )?
            };
            if !ids.insert(row.id) {
                return Err(invalid(
                    "configurations",
                    format!("Duplicate selection: {token}"),
                ));
            }
        }
        if ids.is_empty() {
            return Err(invalid(
                "configurations",
                "Enter at least one configuration name or #ID",
            ));
        }
        Ok(self
            .rows
            .iter()
            .filter(|row| ids.contains(&row.id))
            .collect())
    }

    pub(crate) fn restore(&self, original: &Row) -> Result<(), PluginError> {
        let current = Self::read()?;
        if !current.matches || current.active != self.active {
            original.activate()?;
        }
        let restored = Self::read()?;
        if restored.active != self.active || !restored.matches || restored.rows != self.rows {
            return Err(invalid(
                "design",
                "Could not verify restoration of the original configuration",
            ));
        }
        Ok(())
    }
}

fn unique_row<'a>(
    mut rows: impl Iterator<Item = &'a Row>,
    field: &str,
    token: &str,
) -> Result<&'a Row, PluginError> {
    let row = rows
        .next()
        .ok_or_else(|| invalid(field, format!("Unknown configuration: {token}")))?;
    if rows.next().is_some() {
        return Err(invalid(field, format!("Ambiguous configuration: {token}")));
    }
    Ok(row)
}

impl Row {
    pub(crate) fn activate(&self) -> Result<(), PluginError> {
        let reply = call("config.activate", &json!({"row": self.id}))?;
        if reply["matches"].as_bool() != Some(true)
            || reply["active"].as_str() != Some(self.name.as_str())
            || !reply["errors"].as_array().is_some_and(Vec::is_empty)
        {
            return Err(invalid(
                "design",
                format!("Could not activate {}", self.name),
            ));
        }
        Ok(())
    }

    pub(crate) fn validate_bodies(&self) -> Result<(), PluginError> {
        let inspection = call(
            "document.inspect",
            &json!({"bodies":true,"timeline":false,"measure":false}),
        )?;
        if !inspection["bodies"]
            .as_array()
            .is_some_and(|bodies| !bodies.is_empty())
        {
            return Err(invalid(
                "design",
                format!(
                    "Configuration {} has no bodies; export has not started",
                    self.name
                ),
            ));
        }
        Ok(())
    }
}
