param(
    [string]$Mode = "release"
)

$Target = "thumbv6m-none-eabi"

Write-Host "Building ($Mode)..."

cargo build --$Mode

if ($LASTEXITCODE -ne 0) {
    Write-Error "Build failed."
    exit 1
}

$CargoToml = Get-Content "Cargo.toml"
$NameLine = $CargoToml | Where-Object { $_ -match '^name\s*=' }
$CrateName = ($NameLine -split '"')[1]

$ElfPath = "target/$Target/$Mode/$CrateName"

if (!(Test-Path $ElfPath)) {
    Write-Error "ELF not found: $ElfPath"
    exit 1
}

Write-Host "Converting to UF2..."
elf2uf2-rs $ElfPath

$Uf2Path = "$ElfPath.uf2"

if (!(Test-Path $Uf2Path)) {
    Write-Error "UF2 conversion failed."
    exit 1
}

# RPI-RP2ドライブ検出
$Drive = Get-Volume | Where-Object { $_.FileSystemLabel -eq "RPI-RP2" }

if ($Drive -eq $null) {
    Write-Warning "RPI-RP2 drive not found. Skipping copy."
    exit 0
}

$Dest = "$($Drive.DriveLetter):\"
Write-Host "Copying to $Dest"

Copy-Item $Uf2Path $Dest -Force

Write-Host "Done."