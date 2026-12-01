use crate::configuration::Table;
use crate::craft::plugin::types::{Datum, PluginError, Value as Cell};
use crate::craft::plugin::ui::{
    self, ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode,
    TableSpec, UiEvent, Widget,
};
use crate::{call, invalid, parse, Options, Plugin, Scope};
use serde_json::{json, Value};

const PANEL: &str = "configurations";
const ROWS: &str = "/configurations";

impl crate::exports::craft::plugin::ui_provider::Guest for Plugin {
    fn describe() -> Declarations {
        let button = |label: &str, entry: &str| ButtonSpec {
            label: label.into(),
            icon: None,
            entry: entry.into(),
        };
        let column = |key: &str, label: &str| Column {
            key: key.into(),
            label: label.into(),
            unit: None,
        };
        Declarations {
            ui_version: 1,
            workspaces: vec![],
            panels: vec![PanelSpec {
                id: PANEL.into(),
                title: "Configuration Batch Exporter".into(),
                zones: vec![DockZone::Right],
                layout: Layout {
                    root: 0,
                    nodes: vec![
                        Node {
                            widget: Widget::Group(vec![1, 2, 3]),
                        },
                        Node {
                            widget: Widget::Toolbar(vec![
                                button("Refresh", "refresh-configurations"),
                                button("Export selected", "export-selected"),
                                button("Export all", "export-all"),
                            ]),
                        },
                        Node {
                            widget: Widget::Table(TableSpec {
                                bind: ROWS.into(),
                                row_id: "id".into(),
                                columns: vec![column("name", "Configuration")],
                                select: SelectionMode::Multi,
                                on_select: None,
                                on_edit: None,
                            }),
                        },
                        Node {
                            widget: Widget::Text(
                                "Ctrl-click to select multiple configurations.".into(),
                            ),
                        },
                    ],
                },
            }],
        }
    }

    fn on_event(_event: UiEvent) -> Result<(), PluginError> {
        Ok(())
    }
    fn on_enter(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }
    fn on_exit(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }
}

fn document_token() -> Result<String, PluginError> {
    let state = call("document.revision", &json!({}))?;
    let id = state["document_id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or_else(|| invalid("design", "Could not identify the open design"))?;
    let revision = state["revision"]
        .as_u64()
        .ok_or_else(|| invalid("design", "Could not read the design revision"))?;
    Ok(format!("{id}:{revision}:"))
}

pub(crate) fn refresh() -> Result<String, PluginError> {
    let token = document_token()?;
    let table = Table::read()?;
    let mut cells = Vec::with_capacity(table.rows.len() * 2);
    for (index, row) in table.rows.iter().enumerate() {
        cells.push(Datum {
            path: format!("{ROWS}/{index}/id"),
            value: Cell::Text(format!("{token}{}", row.id)),
        });
        cells.push(Datum {
            path: format!("{ROWS}/{index}/name"),
            value: Cell::Text(row.name.clone()),
        });
    }
    ui::clear_data(PANEL)?;
    ui::set_data(PANEL, &cells)?;
    ui::show_panel(PANEL, true)?;
    Ok(json!({"configurations": table.rows.len()}).to_string())
}

pub(crate) fn selection(params: &str) -> Result<Options, PluginError> {
    let params: Value = parse(params, "params")?;
    let rows = params["row"]
        .as_str()
        .filter(|rows| !rows.is_empty())
        .ok_or_else(|| invalid("row", "Select at least one configuration in the list"))?;
    let token = document_token()?;
    let mut configurations = Vec::new();
    for row in rows.split(',') {
        let id = row.strip_prefix(&token).and_then(|id| id.parse::<u64>().ok())
            .ok_or_else(|| invalid("row", "The active design changed. Refresh the list and select the configurations again."))?;
        configurations.push(format!("#{id}"));
    }
    Ok(Options {
        scope: Scope::Selected,
        configurations: configurations.join(" | "),
    })
}
