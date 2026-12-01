# Windows SolidCraft 0.52.0 verification

## Automated coverage

Seventeen official plugin cases cover complete and selected exports, configuration mismatch and invalid regeneration, access denials, existing names, UI list setup, and invalid panel selections. A prior real-host panel event test verified selecting two rows and rejecting stale selection. The current release verification installed the v0.2.4 package into scratch directories. It exported and independently reimported 40 files across the six scenarios.

| Fixture | Configurations | Closed bodies per STEP | Plugin job (ms) | Equivalent native commands (ms) | Standalone preflight (ms) |
|---|---:|---:|---:|---:|---:|
| Two bodies | 1 | 2 | 92 | 3 | 1 |
| Two bodies | 3 | 2 | 127 | 18 | 14 |
| Two bodies | 10 | 2 | 220 | 69 | 49 |
| Two bodies | 20 | 2 | 360 | 135 | 102 |
| Assembly | 3 | 3 | 135 | 20 | 14 |
| 27-body assembly | 3 | 27 | 238 | 147 | 121 |

One run per scenario in the local headless CLI. The plugin column measures the `plugin.run` command including guest start and checks. The native comparison measures activation, export and restoration across the same rows in a separate invocation. The standalone preflight measures activation and body inspection separately and is an approximation of the plugin's preflight cost. These are synthetic fixtures, with no timings for production CAD, NAS output or other machines. Exact timings, activation/export splits and output sizes are in `release-verification.json`.

For every scenario the original active row and configuration table were restored, the source file hash was unchanged, and reimported body counts and volumes matched. Both assembly fixtures retained two Rail occurrences under the same parent as a separate Spacer, including the Rail placement translated 55 mm.

The v0.2.2 10-million-fuel default exhausted during the representative 20-configuration run. v0.2.3 requests 200 million fuel and passed that case. The two-pass preflight is retained for early failure detection.

## Desktop cancellation

The user exercised **Export all** and clicked Stop in SolidCraft Desktop on v0.2.3. The app reported that the running job was stopped during computation and reported that the design was unchanged. This confirms that the desktop accepts cancellation. The screenshot does not establish the number of files remaining, whether a native write was already underway, or the before-and-after Undo and modified status. Native STEP files already written or being written can remain. The packaged cancellation fixture allows repeating this check in an isolated export folder.

Version 0.2.4 changes licensing, version metadata, and documentation. It uses the same export code and runtime limits as 0.2.3.
