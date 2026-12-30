# Instala o Kage RGB só para este usuário: copia os programas e cria o atalho no menu Iniciar e, na primeira vez, na área de trabalho.
# Uso, na pasta do projeto: cargo build --release; powershell -ExecutionPolicy Bypass -File tools\instalar.ps1
# Só a memória RAM pede administrador, e uma vez: se o ajudante instalado for outro, o Windows pergunta.
param([switch]$SemMemoria)
$ErrorActionPreference = 'Stop'
$origem = Join-Path $PSScriptRoot '..\target\release'
$destino = Join-Path $env:LOCALAPPDATA 'Programs\Kage RGB'
$programas = 'kage-rgb', 'kage-rgb-engine', 'kage-rgb-memory'
foreach ($nome in $programas) {
    if (-not (Test-Path "$origem\$nome.exe")) { throw "Falta $nome.exe: rode cargo build --release antes." }
}
# O motor sai por conta própria, para deixar as luzes numa cor parada; a janela pode fechar na hora.
Get-Process kage-rgb -ErrorAction SilentlyContinue | Stop-Process -Force
if (Get-Process kage-rgb-engine -ErrorAction SilentlyContinue) { cmd /c 'taskkill /IM kage-rgb-engine.exe >nul 2>&1' }
for ($i = 0; $i -lt 20 -and (Get-Process kage-rgb-engine -ErrorAction SilentlyContinue); $i++) { Start-Sleep -Milliseconds 200 }
Get-Process kage-rgb-engine -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 300
$primeira = -not (Test-Path $destino)
New-Item -ItemType Directory -Force $destino | Out-Null
foreach ($nome in $programas) { Copy-Item "$origem\$nome.exe" $destino -Force }
# O da área de trabalho só na primeira vez: quem o apagou não o quer de volta.
$lugares = @(Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs')
if ($primeira) { $lugares += [Environment]::GetFolderPath('Desktop') }
foreach ($lugar in $lugares) {
    $atalho = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $lugar 'Kage RGB.lnk'))
    $atalho.TargetPath = "$destino\kage-rgb.exe"
    $atalho.WorkingDirectory = $destino
    $atalho.Description = 'Controla as luzes do computador'
    $atalho.Save()
}
$ajudante = Join-Path $env:ProgramFiles 'Kage RGB\kage-rgb-memory.exe'
if (-not $SemMemoria -and (Test-Path $ajudante) -and (Get-FileHash $ajudante).Hash -ne (Get-FileHash "$destino\kage-rgb-memory.exe").Hash) {
    try { Start-Process "$destino\kage-rgb-memory.exe" -ArgumentList install -Verb RunAs -Wait } catch { Write-Warning 'O ajudante da memória ficou na versão anterior.' }
}
Start-Process "$destino\kage-rgb.exe"
Write-Output "Instalado em $destino"
