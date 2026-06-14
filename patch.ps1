# 1. Read raw SVD, apply casing fix and remove GLOBAL_ prefix
write-host "Reading raw SVD and applying text replacements (Fixing case & Removing GLOBAL_)..."
$rawContent = Get-Content .\nrf54l15_application.svd
$replacedContent = $rawContent -replace 'read-writeonce', 'read-writeOnce' -replace 'writeonce', 'writeOnce' -replace 'GLOBAL_', ''

# 2. Parse the replaced text into a structured XML object
[xml]$svd = $replacedContent

# 3. List of target peripherals to inject missing interrupt
$targetPeripherals = @("CLOCK_NS", "POWER_NS", "CLOCK_S", "POWER_S")

# 4. Inject <interrupt> element (IRQ: 261) into target peripherals
write-host "Injecting missing CLOCK/POWER interrupt (IRQ: 261)..."
foreach ($pName in $targetPeripherals) {
    $p = $svd.device.peripherals.peripheral | Where-Object { $_.name -eq $pName }
    
    if ($p -ne $null) {
        $interruptNode = $svd.CreateElement("interrupt")
        $nameNode = $svd.CreateElement("name")
        $nameNode.InnerText = "CLOCK_POWER"
        $null = $interruptNode.AppendChild($nameNode)
        $valueNode = $svd.CreateElement("value")
        $valueNode.InnerText = "261"
        $null = $interruptNode.AppendChild($valueNode)
        $null = $p.AppendChild($interruptNode)
    }
}

# 5. Fix VPR TASKS_TRIGGER and EVENTS_TRIGGERED array sizes (dim) from 7 to 23 (0x17)
write-host "Fixing VPR TASKS_TRIGGER and EVENTS_TRIGGERED array sizes (dim -> 0x17)..."
$vprRegisters = $svd.SelectNodes("//peripheral[contains(groupName, 'VPR')]/registers/register[name='TASKS_TRIGGER[%s]' or name='EVENTS_TRIGGERED[%s]']")
foreach ($reg in $vprRegisters) {
    if ($reg.dim -ne $null) {
        $reg.dim = "0x17"
    }
}

# 6. 【バグ修正・完全版】重複列挙型の選別排除ロジック
write-host "Sanitizing duplicate enum values and generating audit report..."
$enumBlocks = $svd.SelectNodes("//enumeratedValues")

# レポート用のテキストバッファを初期化
$reportLines = @()
$reportLines += "================================================================================"
$reportLines += "SVD ENUM DUPLICATION AUDIT REPORT"
$reportLines += "Generated on: $(Get-Date)"
$reportLines += "================================================================================"
$reportLines += ""

foreach ($block in $enumBlocks) {
    $pNode = $block; while ($pNode -ne $null -and $pNode.LocalName -ne "peripheral") { $pNode = $pNode.ParentNode }
    $rNode = $block; while ($rNode -ne $null -and $rNode.LocalName -ne "register") { $rNode = $rNode.ParentNode }
    $fNode = $block; while ($fNode -ne $null -and $fNode.LocalName -ne "field") { $fNode = $fNode.ParentNode }
    
    $pName = if ($pNode -and $pNode.SelectSingleNode("name")) { $pNode.SelectSingleNode("name").InnerText } else { "Unknown" }
    $rName = if ($rNode -and $rNode.SelectSingleNode("name")) { $rNode.SelectSingleNode("name").InnerText } else { "Unknown" }
    $fName = if ($fNode -and $fNode.SelectSingleNode("name")) { $fNode.SelectSingleNode("name").InnerText } else { "Unknown" }

    $valueGroups = @{}
    $enumValues = @()
    foreach ($enum in $block.enumeratedValue) { $enumValues += $enum }
    
    foreach ($enum in $enumValues) {
        $v = $enum.value
        if ($v -eq $null) { continue }
        
        if (-not $valueGroups.ContainsKey($v)) {
            $valueGroups[$v] = @()
        }
        $valueGroups[$v] += $enum
    }
    
    foreach ($v in $valueGroups.Keys) {
        $group = $valueGroups[$v]
        if ($group.Count -le 1) { continue } # 重複がなければスキップ
        
        $evaluatedGroup = @()
        foreach ($enum in $group) {
            $isDeprecated = $false
            $finalDesc = "No description"
            
            $descNode = $enum.SelectSingleNode("description")
            if ($descNode -ne $null -and $descNode.InnerText -ne $null) {
                $finalDesc = $descNode.InnerText.Trim()
                if ($finalDesc -match "deprecated") {
                    $isDeprecated = $true
                }
            }

            $evaluatedGroup += [PSCustomObject]@{
                Node         = $enum
                IsDeprecated = $isDeprecated
                Name         = $enum.name
                Desc         = $finalDesc
            }
        }
        
        # 【修正】@(...) で囲うことで、要素が1つでも確実に「配列」としてキャストし、.Count を正常に機能させる
        $cleanNodes = @($evaluatedGroup | Where-Object { -not $_.IsDeprecated })
        
        $nodeToKeep = $null
        if ($cleanNodes -ne $null -and $cleanNodes.Count -gt 0) {
            # 健全なノードが存在すれば、その中から選ぶ（非推奨がDROPされる）
            $nodeToKeep = $cleanNodes[0].Node
        } else {
            # すべてが非推奨、またはすべてが健全なら、最初のものを残す
            $nodeToKeep = $evaluatedGroup[0].Node
        }
        
        # --- レポートへの書き出し処理 ---
        $reportLines += "LOCATION: $pName > $rName > $fName"
        $reportLines += "CONFLICT VALUE: $v"
        $reportLines += "--------------------------------------------------------------------------------"
        foreach ($item in $evaluatedGroup) {
            $status = if ($item.Node -eq $nodeToKeep) { "[KEEP]" } else { "[DROP]" }
            $depTag = if ($item.IsDeprecated) { " (DEPRECATED)" } else { "" }
            $reportLines += "  $status Name: $($item.Name) | Desc: $($item.Desc)$depTag"
        }
        $reportLines += "================================================================================"
        $reportLines += ""
        # --------------------------------
        
        # 実際のXMLから不要ノードを削除
        foreach ($item in $evaluatedGroup) {
            if ($item.Node -ne $nodeToKeep) {
                $null = $block.RemoveChild($item.Node)
            }
        }
    }
}

# レポートをUTF-8でファイル出力
$reportLines | Out-File -FilePath .\svd_duplicates_report.txt -Encoding utf8

# 7. Save the final patched SVD file
write-host "Saving patched SVD to nrf54l15_application_clean.svd..."
$svd.Save((Join-Path $pwd "nrf54l15_application_clean.svd"))
write-host "All patches and intelligent sanitizations applied successfully!" -ForegroundColor Green