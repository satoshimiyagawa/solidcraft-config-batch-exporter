param(
    [Parameter(Mandatory)]
    [string] $SolidCraftSource
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$Project = $PSScriptRoot
$Package = Join-Path $Project 'configuration-batch-exporter'
$Wit = Join-Path $Project 'wit'
$SourceWit = Join-Path $SolidCraftSource 'crates/craft-plugin/wit/plugin.wit'

foreach ($tool in @('cargo','wasm-tools','solidcraft-cli')) {
    Get-Command $tool -ErrorAction Stop | Out-Null
}
if ((solidcraft-cli --version).Trim() -ne 'solidcraft-cli 0.52.0') {
    throw 'Use SolidCraft CLI 0.52.0 for the pinned PoC.'
}
if (!(Test-Path -LiteralPath $SourceWit -PathType Leaf)) {
    throw 'Pass the SolidCraft source directory containing the official WIT.'
}
$sourceText = Get-Content -LiteralPath $SourceWit -Raw
$packageMatch = [regex]::Match($sourceText, '(?m)^package craft:plugin@0\.2\.0;')
if (!$packageMatch.Success) {
    throw 'The SolidCraft source must provide craft:plugin@0.2.0.'
}

# Extract the interfaces used by this plugin from the official WIT.
$interfaces = @('types', 'commands', 'log', 'control', 'files', 'clock', 'entry', 'ui', 'ui-provider')
$definitions = foreach ($interface in $interfaces) {
    $pattern = '(?ms)^interface ' + [regex]::Escape($interface) + ' \{.*?^\}'
    $definition = [regex]::Match($sourceText, $pattern)
    if (!$definition.Success) {
        throw "Missing interface in official WIT: $interface"
    }
    $definition.Value
}
$world = @'
world panel-plugin {
    import commands;
    import log;
    import control;
    import files;
    import clock;
    import ui;
    export entry;
    export ui-provider;
}
'@
New-Item -ItemType Directory -Path $Wit -Force | Out-Null
$panelWit = (@($packageMatch.Value) + @($definitions) + @($world)) -join ([Environment]::NewLine + [Environment]::NewLine)
# wit-bindgen 0.46 rejects a hyphen followed by a numeral. Renaming these
# enum labels for Rust codegen preserves their order and numeric ABI.
$panelWit -replace '(?<=\bseries)-(?=[1-8]\b)', '' |
    Set-Content -LiteralPath (Join-Path $Wit 'plugin.wit') -Encoding utf8NoBOM

Push-Location $Project
try {
    $core = 'target/wasm32-unknown-unknown/release/solidcraft_config_batch_exporter.wasm'
    $officialWit = 'target/panel-interface.wit'
    cargo build --locked --release --target wasm32-unknown-unknown
    Set-Content -LiteralPath $officialWit -Value $panelWit -Encoding utf8NoBOM
    wasm-tools strip -d '^component-type' $core -o 'target/panel-core.wasm'
    wasm-tools component embed --world panel-plugin $officialWit 'target/panel-core.wasm' -o 'target/panel-embedded.wasm'
    wasm-tools component new 'target/panel-embedded.wasm' -o (Join-Path $Package 'configuration-batch-exporter.wasm')
    solidcraft-cli run 'fixture.json' --param-check strict --save (Join-Path $Package 'tests/fixture.sc') --quiet
    solidcraft-cli run 'fixture-invalid.json' --param-check strict --save (Join-Path $Package 'tests/fixture-invalid.sc') --quiet
    solidcraft-cli run 'fixture-mismatch.json' --in (Join-Path $Package 'tests/fixture.sc') --param-check strict --save (Join-Path $Package 'tests/fixture-mismatch.sc') --quiet
    solidcraft-cli plugin check $Package --json
    solidcraft-cli plugin test $Package --require-cases --out (Join-Path $Project 'test-output') --json
} finally {
    Pop-Location
}
