$ErrorActionPreference = "Stop"
$Root = Resolve-Path "$PSScriptRoot\..\.."
Set-Location $Root
cargo build --release --locked -p mdview-app
wix build -arch x64 packaging\windows\mdview.wxs -o dist\MD-View-1.0.0-rc.18.msi
Get-FileHash dist\MD-View-1.0.0-rc.18.msi -Algorithm SHA256 | Out-File dist\MD-View-1.0.0-rc.18.msi.sha256
