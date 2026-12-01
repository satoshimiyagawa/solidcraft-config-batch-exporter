param([Parameter(Mandatory)][string]$InstallZip)
$ErrorActionPreference='Stop'
$work=Join-Path $PSScriptRoot ('verification-'+[guid]::NewGuid())
$null=New-Item -ItemType Directory -Path $work
$zip=(Resolve-Path -LiteralPath $InstallZip).Path
$check=solidcraft-cli plugin check $zip --json | Out-String | ConvertFrom-Json -AsHashtable
if($LASTEXITCODE -ne 0 -or !$check.ok){throw 'Plugin check failed'}
function Save-Recipe($recipe,$path){
    ConvertTo-Json -InputObject @($recipe) -Depth 18 | Set-Content -LiteralPath $path -Encoding utf8NoBOM
}
function Invoke-Recipe($recipe,$path,$design,$plugins){
    Save-Recipe $recipe "$path.json"
    $argsList=@('run',"$path.json",'--param-check','strict','--results','--timings','--quiet','--json-out',"$path-results.json")
    if($design){$argsList+=@('--in',$design)}
    if($plugins){$argsList+=@('--plugins-dir',$plugins)}
    solidcraft-cli @argsList
    if($LASTEXITCODE -ne 0){throw (Get-Content "$path-results.json" -Raw)}
    Get-Content "$path-results.json" -Raw | ConvertFrom-Json -AsHashtable
}
function Measure-Step($file,$out){
    solidcraft-cli eval --in $file --quiet --json-out $out
    if($LASTEXITCODE -ne 0){throw "Reimport failed: $file"}
    Get-Content $out -Raw|ConvertFrom-Json -AsHashtable
}
function Near($actual,$expected){
    [math]::Abs($actual-$expected) -le 0.000001
}
function New-Fixture($kind,$count,$folder){
    $steps=@(@{command='parameters.add';params=@{name='span';expression='12 mm';unit='mm'}})
    if($kind -in @('assembly','complex')){
        $steps+=@{command='component.create';params=@{name='Rail'}}
    }
    $steps+=@{command='solid.box';params=@{length='span';width='8 mm';height='6 mm';body_name='RailBody'}}
    if($kind -in @('assembly','complex')){
        $steps+=@{command='component.activate';params=@{component='root'}}
        $steps+=@{command='occurrence.copy';params=@{component='Rail';translate=@(55,0,0)}}
        $steps+=@{command='component.create';params=@{name='Spacer';parent='root'}}
    }
    $steps+=@{command='solid.box';params=@{length='5 mm';width='4 mm';height='3 mm';corner=@(0,20,0);body_name='SpacerBody'}}
    if($kind -eq 'complex'){
        for($i=1;$i -le 24;$i++){
            $steps+=@{command='solid.box';params=@{length='span';width='3 mm';height='2 mm';corner=@(0,(25+$i*5),0)}}
        }
    }
    if($kind -in @('assembly','complex')){
        $steps+=@{command='component.activate';params=@{component='root'}}
    }
    $steps+=@{command='config.column';params=@{param='span'}}
    for($i=0;$i -lt $count;$i++){
        $steps+=@{command='config.row';params=@{name=('V{0:d2}' -f ($i+1));values=@{'param:span'="$($i+12) mm"}}}
    }
    $steps+=@{command='config.activate';params=@{row='V01'}}
    Save-Recipe $steps "$folder/fixture.json"
    $design="$folder/$kind-$count.sc"
    solidcraft-cli run "$folder/fixture.json" --param-check strict --save $design --quiet
    if($LASTEXITCODE -ne 0){throw "Fixture failed: $kind"}
    $design
}
$results=@()
foreach($scenario in @(@('bodies',1),@('bodies',3),@('bodies',10),@('bodies',20),@('assembly',3),@('complex',3))){
    $kind=$scenario[0]
    $count=$scenario[1]
    $folder=Join-Path $work "$kind-$count"
    $null=New-Item -ItemType Directory -Path $folder,"$folder/exports","$folder/native","$folder/plugins"
    $env:SOLIDCRAFT_SETTINGS_DIR="$folder/settings"
    $design=New-Fixture $kind $count $folder
    $sourceHash=(Get-FileHash -LiteralPath $design).Hash
    $plugin=@(
        @{command='plugin.install';params=@{path=$zip;approve=@{command_groups=@('file');folders=@(@{name='exports';path="$folder/exports";read=$true;write=$true})}}}
        @{command='config.table';params=@{}}
        @{command='plugin.run';params=@{path="$folder/plugins/configuration-batch-exporter";approval=$check.approval;entry='export-all'}}
        @{command='config.table';params=@{}}
    )
    $reply=Invoke-Recipe $plugin "$folder/plugin" $design "$folder/plugins"
    $out=$reply.results[2].result.outputs
    if($out.Count -ne $count -or $reply.results[3].active -ne 'V01' -or !$reply.results[3].matches -or (Get-FileHash -LiteralPath $design).Hash -ne $sourceHash){throw 'Batch or source verification failed'}
    $beforeTable=$reply.results[1].rows | ConvertTo-Json -Depth 15 -Compress
    $afterTable=$reply.results[3].rows | ConvertTo-Json -Depth 15 -Compress
    if($beforeTable -cne $afterTable){throw 'Configuration rows changed'}
    $native=@()
    $preflight=@()
    for($i=0;$i -lt $count;$i++){
        $row='V{0:d2}' -f ($i+1)
        $activate=@{command='config.activate';params=@{row=$row}}
        $native+=@($activate,@{command='file.export';params=@{path="$folder/native/$row.step";format='step'}})
        $preflight+=@($activate,@{command='document.inspect';params=@{bodies=$true;measure=$false;timeline=$false}})
    }
    $native+=@{command='config.activate';params=@{row='V01'}}
    $nativeReply=Invoke-Recipe $native "$folder/native-run" $design
    $preflightReply=Invoke-Recipe $preflight "$folder/preflight" $design
    for($i=0;$i -lt $count;$i++){
        $file=Join-Path "$folder/exports" $out[$i].filename
        $m=Measure-Step $file "$folder/measure-$i.json"
        $expectedBodies=2
        $expectedVolume=($i+12)*48+60
        if($kind -in @('assembly','complex')){$expectedBodies=3;$expectedVolume+=($i+12)*48}
        if($kind -eq 'complex'){$expectedBodies+=24;$expectedVolume+=24*($i+12)*6}
        if($m.body_count -ne $expectedBodies -or ! (Near $m.total.volume_mm3 $expectedVolume) -or @($m.bodies|Where-Object {!$_.closed}).Count){throw "Geometry mismatch for $file"}
        if($kind -in @('assembly','complex')){
            $rail=@($m.bodies|Where-Object {Near $_.volume_mm3 (($i+12)*48)})
            $placed=@($rail|Where-Object {Near $_.bbox.min[0] 55})
            if($rail.Count -ne 2 -or $placed.Count -ne 1){throw "Missing translated instance in $file"}
            $structure=Invoke-Recipe @(@{command='component.list';params=@{compact=$true}}) "$folder/components-$i" $file
            $parts=@($structure.results[0].components)
            $railPart=@($parts|Where-Object name -eq 'Rail')
            $spacerPart=@($parts|Where-Object name -eq 'Spacer')
            if($railPart.Count -ne 1 -or $spacerPart.Count -ne 1 -or
                $railPart[0].parent -ne $spacerPart[0].parent -or
                $railPart[0].occurrences.Count -ne 2 -or $spacerPart[0].occurrences.Count -ne 1){
                throw "STEP assembly hierarchy mismatch for $file"
            }
        }
    }
    $results+=[ordered]@{
        model=$kind;configurations=$count
        plugin_ms=($reply.timings|Where-Object command -eq 'plugin.run').ms
        native_ms=$nativeReply.total_ms
        standalone_preflight_ms=$preflightReply.total_ms
        native_activation_ms=($nativeReply.timings|Where-Object command -eq 'config.activate'|Measure-Object ms -Sum).Sum
        native_step_ms=($nativeReply.timings|Where-Object command -eq 'file.export'|Measure-Object ms -Sum).Sum
        step_bytes=($out|Measure-Object bytes -Sum).Sum
        source_unchanged=$true
        reimports_passed=$count
        body_count_per_file=$expectedBodies
        assembly_occurrences=if($kind -in @('assembly','complex')){3}else{0}
    }
    $results[-1] | ConvertTo-Json -Compress
}
$results|ConvertTo-Json -Depth 8|Set-Content "$PSScriptRoot/release-verification.json" -Encoding utf8NoBOM
