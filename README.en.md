# Configuration Batch Exporter 0.2.4

[日本語](README.md) · [English](README.en.md)

An unofficial community command plugin for SolidCraft. The tested host is Windows SolidCraft 0.52.0.

## Install and export

1. Download `ConfigurationBatchExporter_0.2.4_Install.zip` from the v0.2.4 release assets. In SolidCraft, open **Preferences > Plugins > Install plugin** and select the install ZIP as-is. If updating, approve replacement and reselect the approved read/write exports folder when prompted.
2. Open a design with an active configuration, then choose **open-configurations** from the plugin ribbon.
3. Select rows in the right-side list. Use Ctrl-click to select multiple rows. Choose **Export selected** or **Export all**. Use **Refresh** after the model or its configurations change.
4. The exporter writes one STEP per target configuration using SolidCraft's native writer. Existing names receive a numbered suffix. The plugin runs without network access.

The right dock is the initial placement. The desktop host manages any manual placement changes.

## Checks and limitations

- The plugin validates the selected configurations before writing. A preflight error leaves the destination untouched. After writing starts, a native export failure stops subsequent exports and may leave earlier STEP files. There is no automatic retry, rollback of native STEP files, or durable plugin failure log.
- Concurrent file creation after the last collision check can still race a native write. Export to a folder without other simultaneous writers.
- The plugin restores and verifies the original configuration. The check rejects a design whose active configuration no longer matches. A successful batch may add one Undo entry.
- Successful small exports are read back and checked for STEP header and size. Large outputs report the host-confirmed byte count. A permission or read limit encountered during collision checks can stop the run.
- The user verified that Stop cancels the desktop job. Native STEP writes already started may finish. See Verification.md for the evidence and its scope.

## License

The plugin is available under [MIT](LICENSE). Upstream interfaces and dependencies retain their respective notices. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

## Build and verify

Use PowerShell 7, Rust with the wasm32-unknown-unknown target, wasm-tools, and SolidCraft CLI 0.52.0. Run `build-and-test.ps1 -SolidCraftSource <source-root>`. The current package uses the official WIT interfaces extracted from a supplied 0.53.0 tree, with original ABI names embedded in the component.

Run `verify-release.ps1 -InstallZip <installer.zip>` for the performance and reimport checks. It creates isolated settings, plugin and output folders for each scenario. See [Verification.md](Verification.md) for results and the benchmark method.
